//! The living world in a session (API-41): reads the campaign and world files, keeps the
//! world, travels it, and builds the DM's world view. `projection.rs` turns that view into a
//! player's.
//!
//! The world itself is `nat20_world` (serde only, decision 0057); this module is the bridge to
//! the wire. Core is reached only through the adapter: the session moves core's time.

use std::path::{Path, PathBuf};

use nat20_api_contract::{
    Ability, CaravanView, CardChoiceDm, CardChoiceView, CardDecided, CardDm, CardSaid, CardTarget,
    CardWhen, CargoView, CarriedItem, Carries, ClockView, Coins, DeedDm, ErrorCode, EscortBlade,
    EscortDm, EscortView, EventKind, Handle, LegView, MapSheet, MarginNoteDm, MilesToday, NoteHand,
    NpcAttitude, NpcDm, NpcRemembers, NpcSeen, OfferedCard, OwnMoveDm, Pace, PeopleView, PlaceDm,
    ReachView, RejectReason, RoadDm, RosterWorld, Side, Skill, Terrain, TripLegView, TripView,
    WagonView, Watch, WorldDm, WorldPosition,
};
use nat20_world as world;
use serde::de::DeserializeOwned;

use crate::{
    adapter::{game::NpcNow, monster},
    errors::{error, rejected},
    paths, scene,
};

/// The campaign file in a scenario pack.
pub const CAMPAIGN_FILE: &str = "campaign.json";

/// A running campaign: the world, the party that travels with the caravan, and the road scene.
#[derive(Debug, Clone)]
pub struct Campaign {
    /// The world
    pub world: world::World,
    /// The creatures that travel with the caravan, carried into every scene a journey loads
    pub party: Vec<Handle>,
    /// The scene for the road and for places without a scene of their own
    pub road_scene: String,
    /// The human's creature, when a human plays: it breaks a tied Blade vote
    pub human: Option<String>,
    /// The world map's id, `worlds/<id>/`
    pub map_id: String,
    /// Wages due and not paid yet: the escort's advance, paid once the campaign has started
    pub due: Vec<world::Wage>,
    /// How this contract took up the world the last one left, when it did (ENG-37): logged
    /// as `trip_to_start` (API-51) for the DM to tell in one line
    pub carried: Option<world::Carried>,
    /// The roster's contract was under way and goes on; false when this campaign starts a
    /// contract of its own (API-51)
    pub resumed: bool,
    /// The party map's margin notes, when the world has them (decision 0104)
    pub margin: Option<world::MarginFile>,
}

impl Campaign {
    /// The margin notes as the DM sees them (decision 0104): from the places the party knows
    /// and the deeds the world remembers.
    pub fn notes(&self) -> Vec<MarginNoteDm> {
        let state = &self.world.state;
        self.margin.as_ref().map_or_else(Vec::new, |m| {
            notes_dm(
                m,
                |p| state.discovered.contains(p),
                |d| state.deeds.contains_key(d),
            )
        })
    }

    /// Reads `campaign.json` from the pack and its world from `<pack>/worlds/<id>/`, else from
    /// the shared worlds directory, and checks that every scene a journey can load exists.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn read(
        data_dir: &Path,
        party: Vec<Handle>,
        human: Option<String>,
        saved: Option<&RosterWorld>,
    ) -> Result<Self, nat20_api_contract::ApiError> {
        let file: world::CampaignFile = read_json(&data_dir.join(CAMPAIGN_FILE), "campaign")?;
        let setup = file.world;
        if !scene::is_plain_name(&setup.map) {
            return Err(bad(format!(
                "The campaign's world id {:?} is not a plain name.",
                setup.map
            )));
        }
        let dir = world_dir(data_dir, &setup.map);
        let mut map: world::WorldMap = read_json(&dir.join("map.json"), "world map")?;
        // A shared map names no scenes: the pack says which of its scenes each place loads (MAP-7).
        setup
            .place_scenes(&mut map)
            .map_err(|e| bad(format!("The campaign's scenes: {e}.")))?;
        let goods: world::Goods = read_json(&dir.join("goods.json"), "goods file")?;
        if setup.day == 0 || setup.hour > 23 {
            return Err(bad(format!(
                "The campaign starts on day {} at hour {}; days count from 1 and hours run 0 to 23.",
                setup.day, setup.hour
            )));
        }
        if let Some(error) = setup
            .caravan
            .overloaded(&goods)
            .map_err(|e| bad(format!("The campaign's caravan: {e}.")))?
        {
            return Err(bad(format!("The campaign's caravan: {error}.")));
        }
        let built = world::World::new(
            map,
            goods,
            setup.route,
            setup.caravan,
            &setup.start,
            world::Clock::at(setup.day, setup.hour, 0),
        )
        .map_err(|e| bad(format!("The campaign's world {}: {e}.", setup.map)))?;
        // A pack's own cards join the world's deck while its contract runs (ENG-38, Q7).
        let deck = read_deck(&dir)?.join(read_deck(data_dir)?);
        check_effects(&deck, &built.goods)?;
        // The customs a choice keeps or breaks are the world's (ENG-39).
        let customs_file = dir.join("customs.json");
        let customs: world::CustomsFile = if customs_file.exists() {
            read_json(&customs_file, "customs file")?
        } else {
            world::CustomsFile::default()
        };
        customs
            .validate()
            .map_err(|e| bad(format!("The world {}'s customs: {e}.", setup.map)))?;
        deck.check_customs(&customs)
            .map_err(|e| bad(format!("The world {}'s deck: {e}.", setup.map)))?;
        // Fights are a recommendation (MAP-11, Q6): what the deck lacks is written to stderr
        // as `deck: ` lines, for the run folder, and never refuses the campaign.
        for warning in deck
            .route_warnings(&built.map, &built.route)
            .into_iter()
            .chain(deck.untagged_fight_warnings(|m| monster::is_person(m.stat())))
        {
            crate::log::log_line!("deck: {warning}");
        }
        let built = built
            .with_deck(deck)
            .map_err(|e| bad(format!("The world {}'s deck: {e}.", setup.map)))?;
        let mut built = built;
        built.state.pack = file.id.clone();
        // A roster from a campaign on this map takes up the world where it was left (API-45).
        // When its contract is done, the world's memory carries over and this campaign's
        // contract starts from it (ENG-37): the clock goes on, the deeds and the deck are kept,
        // and the party travels to the start if it stands elsewhere.
        let mut carried = None;
        let mut resumed = false;
        if let Some(saved) = saved.filter(|w| w.map == setup.map) {
            // Roster format 2 saves the memory and the contract apart (API-51).
            let state: world::SavedWorld =
                serde_json::from_value(saved.state.clone()).map_err(|e| {
                    error(
                        ErrorCode::BadRoster,
                        format!("The roster's world does not read: {e}."),
                    )
                })?;
            match state.resume() {
                // A site session saved a memory and no contract (ENG-44): it is taken up like a
                // finished contract's, the party setting out from the place it was left at.
                Err(memory) => {
                    let Some(place) = memory.left_at.clone() else {
                        return Err(error(
                            ErrorCode::BadRoster,
                            "The roster's world has no contract and no place the party was left at.",
                        ));
                    };
                    let from = world::Position::At { place };
                    carried = Some(built.carry(&from, *memory, setup.hour));
                }
                Ok(state) if !state.escort.as_ref().is_some_and(|e| e.done) => {
                    // A contract under way is its own pack's: another pack on this map can't open
                    // it (ENG-38). A roster saved before packs were remembered names none.
                    if let (Some(saved_pack), Some(this)) = (&state.pack, &file.id)
                        && saved_pack != this
                    {
                        return Err(error(
                            ErrorCode::BadRoster,
                            format!(
                                "The party is still on the road in {saved_pack}; finish that journey first."
                            ),
                        ));
                    }
                    // A contract under way is the saved party's: another party can't take it up.
                    let mut state = state;
                    // An own move on the card was checked when it arrived; a roster is read again.
                    if let Some(mv) = state
                        .deck
                        .pending
                        .as_ref()
                        .and_then(|p| p.own_move.as_ref())
                        && !parse_check(&mv.ability, &mv.skill)
                            .is_some_and(|(a, s)| crate::adapter::sheet::skill_fits(a, s))
                    {
                        return Err(error(
                            ErrorCode::BadRoster,
                            format!(
                                "The roster's own move is not a check: {} / {}.",
                                mv.ability, mv.skill
                            ),
                        ));
                    }
                    if state.pack.is_none() {
                        state.pack = file.id.clone();
                    }
                    if let Some(escort) = &state.escort
                        && escort.blades != party.iter().map(|h| h.0.clone()).collect::<Vec<_>>()
                    {
                        return Err(error(
                            ErrorCode::BadRoster,
                            format!(
                                "The roster's escort contract is under way with {}; start the campaign with that party.",
                                escort.blades.join(", ")
                            ),
                        ));
                    }
                    built.state = state;
                    resumed = true;
                }
                Ok(state) => carried = Some(built.carry_memory(state, setup.hour)),
            }
        }
        // The place NPCs (API-48), after the state: a roster's NPCs keep what happened to them.
        let npcs_file = dir.join("npcs.json");
        let npcs: world::NpcFile = if npcs_file.exists() {
            read_json(&npcs_file, "NPC file")?
        } else {
            world::NpcFile::default()
        };
        // A kind is not a name (MAP-24, rule N2): the roster holds people, never an animal.
        if let Some(beast) = npcs.npcs.iter().find(|n| !monster::is_person(&n.monster)) {
            return Err(bad(format!(
                "The world {}'s roster lists {} with the stat block {}, a beast: an animal rides in company.json, never in the roster.",
                setup.map, beast.id, beast.monster
            )));
        }
        // Who may ride with the wagon (ENG-48), checked against the roster.
        let company_file = dir.join("company.json");
        let company: world::CompanyFile = if company_file.exists() {
            read_json(&company_file, "company file")?
        } else {
            world::CompanyFile::default()
        };
        let mut built = built
            .with_npcs(npcs)
            .map_err(|e| bad(format!("The world {}'s NPCs: {e}.", setup.map)))?
            .with_company(company)
            .map_err(|e| bad(format!("The world {}'s company: {e}.", setup.map)))?;
        built.seen_from_met(&party.iter().map(|h| h.0.clone()).collect::<Vec<_>>());
        // A player merchant drives the caravan, so they must travel with it.
        if let world::Owner::Player(owner) = &built.state.caravan.owner
            && !party.iter().any(|h| h.0 == *owner)
        {
            return Err(bad(format!(
                "The caravan's owner {owner} is not in the party, so nobody could drive it."
            )));
        }
        // The escort contract (API-47): the Hired Blades are the party, less a player merchant.
        let (built, due) = match setup.escort {
            Some(terms) => {
                let world::Owner::Npc(_) = &built.state.caravan.owner else {
                    return Err(bad(
                        "The campaign's escort needs an NPC merchant (`npc:<id>`) to pay it; a player merchant pays by hand with give.".to_owned(),
                    ));
                };
                let blades = party.iter().map(|h| h.0.clone()).collect();
                built
                    .with_escort(terms, blades)
                    .map_err(|e| bad(format!("The campaign's escort: {e}.")))?
            }
            None => (built, Vec::new()),
        };
        let margin = read_margin(&dir, &built.map, &setup.map)?;
        let campaign = Self {
            margin,
            world: built,
            party,
            human,
            road_scene: setup.road_scene,
            map_id: setup.map.clone(),
            due,
            carried,
            resumed,
        };
        let mut scenes: Vec<&str> = campaign
            .world
            .map
            .places
            .iter()
            .filter_map(|p| p.scene.as_deref())
            .collect();
        scenes.push(&campaign.road_scene);
        for id in scenes {
            let file = read_scene(data_dir, id)?;
            // A company animal is placed under its id, so no scene creature may hold it (ENG-48).
            if let Some(entry) = campaign.world.company.iter().find(|e| {
                e.monster.is_some()
                    && file
                        .creatures
                        .iter()
                        .chain(file.spawns.iter().flat_map(|s| s.creatures.iter()))
                        .any(|c| c.handle.0 == e.id)
            }) {
                return Err(bad(format!(
                    "The company entry {} is already a creature's handle in scene {id}.",
                    entry.id
                )));
            }
        }
        if let Some(entry) = campaign
            .world
            .company
            .iter()
            .find(|e| e.monster.is_some() && campaign.party.iter().any(|h| h.0 == e.id))
        {
            return Err(bad(format!(
                "The company entry {} is already a party member's handle.",
                entry.id
            )));
        }
        campaign.check_npcs(data_dir)?;
        Ok(campaign)
    }

    /// Checks each place NPC against the scene their place loads: their anchor is in it, no
    /// creature or spawn of it has their id as a handle, and their stat block exists.
    fn check_npcs(&self, data_dir: &Path) -> Result<(), nat20_api_contract::ApiError> {
        self.world
            .check_cast()
            .map_err(|e| bad(format!("The world's deck: {e}.")))?;
        for npc in &self.world.npcs {
            monster::check(&npc.monster).map_err(|e| bad(format!("The NPC {}: {e}", npc.id)))?;
            crate::adapter::game::check_carries(&carries_wire(&npc.carries))
                .map_err(|e| bad(format!("The NPC {}'s carries: {e}.", npc.id)))?;
            // Someone who lives on no place stands in a scene only when a mention places them.
            let (Some(place), Some(anchor)) = (&npc.place, &npc.anchor) else {
                continue;
            };
            let scene_id = self.scene_at(&world::Position::At {
                place: place.clone(),
            });
            let file = read_scene(data_dir, &scene_id)?;
            if !file.anchors.iter().any(|a| a.id == *anchor) {
                return Err(bad(format!(
                    "The NPC {} stands at anchor {anchor}, which scene {scene_id} doesn't have.",
                    npc.id
                )));
            }
            // A scene that places this same person itself (`npc` names them, as the Silent Mill's
            // green places its reeve) stands them there; the world then leaves them be
            // (`npcs_arrive` skips a handle the scene already has).
            let other = |c: &nat20_api_contract::SceneCreature| {
                c.handle.0 == npc.id && c.npc.as_deref() != Some(npc.id.as_str())
            };
            let taken = file.creatures.iter().any(other)
                || file.spawns.iter().any(|s| s.creatures.iter().any(other));
            if taken || self.party.iter().any(|h| h.0 == npc.id) {
                return Err(bad(format!(
                    "The NPC id {} is already a creature's handle in scene {scene_id}.",
                    npc.id
                )));
            }
        }
        Ok(())
    }

    /// The living NPCs of the place the caravan is in, whose scene `scene_id` is, with what each
    /// is placed with: id, stat block, side, anchor, name, carries and Hit Points (none is full).
    pub fn npcs_to_place(&self, scene_id: &str) -> Vec<NpcPlacement> {
        let Some(place) = self.world.place_here() else {
            return Vec::new();
        };
        if self.scene_at(&self.world.state.at) != scene_id {
            return Vec::new();
        }
        self.world
            .npcs_at(place)
            .map(|(def, state)| NpcPlacement {
                id: def.id.clone(),
                monster: def.monster.clone(),
                side: match state.attitude {
                    world::Attitude::Hostile => Side::Hostile,
                    world::Attitude::Friendly | world::Attitude::Indifferent => Side::Neutral,
                },
                anchor: def.anchor.clone().expect("a place NPC has an anchor"),
                name: def.name.clone(),
                carries: carries_wire(&state.carries),
                hp: state.hp,
            })
            .collect()
    }

    /// Where a person a mention names stands in scene `scene_id` (API-58, design rule N4):
    /// their own anchor when they live in the place the party is in and this is its scene, the
    /// scene's `first_anchor` when they own the caravan or stand in the cast of the card on the
    /// table. None for someone dead, unknown, or not with the party.
    pub fn mention_placement(
        &self,
        id: &str,
        scene_id: &str,
        first_anchor: &str,
    ) -> Option<NpcPlacement> {
        let def = self.world.npcs.iter().find(|d| d.id == id)?;
        let state = self.world.state.npcs.get(id).filter(|s| s.alive)?;
        let here = self.world.place_here().is_some_and(|p| {
            def.place.as_deref() == Some(p) && self.scene_at(&self.world.state.at) == scene_id
        });
        let owner = matches!(&self.world.state.caravan.owner, world::Owner::Npc(o) if o == id);
        let on_card = self
            .world
            .state
            .deck
            .pending
            .as_ref()
            .and_then(|p| self.world.deck.card(&p.card))
            .is_some_and(|c| c.cast.iter().any(|who| who == id));
        let anchor = match &def.anchor {
            Some(anchor) if here => anchor.clone(),
            _ if owner || on_card => first_anchor.to_owned(),
            _ => return None,
        };
        Some(NpcPlacement {
            id: def.id.clone(),
            monster: def.monster.clone(),
            side: match state.attitude {
                world::Attitude::Hostile => Side::Hostile,
                world::Attitude::Friendly | world::Attitude::Indifferent => Side::Neutral,
            },
            anchor,
            name: def.name.clone(),
            carries: carries_wire(&state.carries),
            hp: state.hp,
        })
    }

    /// Who joins a card's wagon fight (ENG-48, rule A2), in this order: each wagon's team but
    /// its last animal, the company entries that ride on the contract under way, and the NPC
    /// owner if alive and `owner`.
    pub fn wagon_allies(&self, owner: bool) -> Vec<WagonAlly> {
        let state = &self.world.state;
        let mut allies: Vec<WagonAlly> = state
            .caravan
            .wagons
            .iter()
            .flat_map(|w| {
                let placed = w.team.len().saturating_sub(1);
                w.team[..placed].iter().map(|a| WagonAlly::Animal {
                    wagon: w.n,
                    animal: a.animal.clone(),
                })
            })
            .collect();
        for entry in self.world.riding() {
            let at = entry.at.clone();
            match (&entry.monster, &entry.npc) {
                (Some(monster), _) => allies.push(WagonAlly::Beast {
                    id: entry.id.clone(),
                    monster: monster.clone(),
                    name: entry.name.clone(),
                    at,
                    hurt: entry.hurt,
                }),
                (None, Some(npc)) => {
                    if let Some(person) = self.ally_placement(npc) {
                        allies.push(WagonAlly::Person {
                            person,
                            at,
                            hurt: entry.hurt,
                            owner: false,
                        });
                    }
                }
                (None, None) => {}
            }
        }
        if owner
            && let world::Owner::Npc(id) = &state.caravan.owner
            && !allies
                .iter()
                .any(|a| matches!(a, WagonAlly::Person { person, .. } if person.id == *id))
            && let Some(person) = self.ally_placement(id)
        {
            allies.push(WagonAlly::Person {
                person,
                at: None,
                hurt: false,
                owner: true,
            });
        }
        allies
    }

    /// A living roster person as a wagon fight places them: their stat block, name, carries
    /// and Hit Points, friendly; the anchor is left to the caller.
    fn ally_placement(&self, id: &str) -> Option<NpcPlacement> {
        let def = self.world.npcs.iter().find(|d| d.id == id)?;
        let state = self.world.state.npcs.get(id).filter(|s| s.alive)?;
        Some(NpcPlacement {
            id: def.id.clone(),
            monster: def.monster.clone(),
            side: Side::Neutral,
            anchor: String::new(),
            name: def.name.clone(),
            carries: carries_wire(&state.carries),
            hp: state.hp,
        })
    }

    /// A team animal of wagon `n` died in a fight (ENG-48): one `animal` leaves its team.
    pub fn animal_died(&mut self, n: u32, animal: &str) {
        if let Some(wagon) = self
            .world
            .state
            .caravan
            .wagons
            .iter_mut()
            .find(|w| w.n == n)
            && let Some(i) = wagon.team.iter().position(|a| a.animal == animal)
        {
            wagon.team.remove(i);
        }
    }

    /// The caravan's NPC owner, if an NPC owns it.
    pub fn npc_owner(&self) -> Option<&str> {
        match &self.world.state.caravan.owner {
            world::Owner::Npc(id) => Some(id),
            world::Owner::Player(_) => None,
        }
    }

    /// Whether `id` is a person of the world's roster.
    pub fn knows_npc(&self, id: &str) -> bool {
        self.world.npcs.iter().any(|d| d.id == id)
    }

    /// A person of the roster died in the scene (API-58): the world holds them dead at once,
    /// so a card whose cast holds them is never drawn (rule A8).
    pub fn npc_died(&mut self, id: &str) {
        if let Some(state) = self.world.state.npcs.get_mut(id) {
            state.alive = false;
        }
    }

    /// The escort contract as the party knows it.
    pub fn escort_view(&self) -> Option<EscortView> {
        let terms = self.world.escort.as_ref()?;
        let state = self.world.state.escort.as_ref()?;
        Some(EscortView {
            merchant: self.world.state.caravan.owner.to_string(),
            destination: terms.destination.clone(),
            wage_cp: terms.wage_cp,
            advance_days: terms.advance_days,
            blades: state
                .blades
                .iter()
                .map(|b| EscortBlade {
                    handle: Handle(b.clone()),
                    served: state.served(b),
                    paid_cp: state.paid(b),
                })
                .collect(),
            done: state.done,
        })
    }

    /// The merchant's purse holder (`npc:<id>`) and what it holds, when an escort runs.
    pub fn merchant_purse(&self) -> Option<(String, u64)> {
        let state = self.world.state.escort.as_ref()?;
        Some((self.world.state.caravan.owner.to_string(), state.purse_cp))
    }

    /// A night passed: each Blade not dead has served one more day.
    pub fn escort_night(&mut self, dead: impl Fn(&str) -> bool) {
        if let Some(state) = self.world.state.escort.as_mut() {
            state.night(|b| !dead(b));
        }
    }

    /// The caravan arrived at `place`: the wages due at the destination, if it is that.
    pub fn escort_arrive(&mut self, place: &str, dead: impl Fn(&str) -> bool) -> Vec<world::Wage> {
        let (Some(terms), Some(state)) =
            (self.world.escort.as_ref(), self.world.state.escort.as_mut())
        else {
            return Vec::new();
        };
        state.arrive(terms, place, |b| !dead(b))
    }

    /// Marks a person met: they stand in the scene with the party, and every party character
    /// has seen them here (API-59).
    pub fn met(&mut self, id: &str) {
        if let Some(state) = self.world.state.npcs.get_mut(id) {
            state.met = true;
        }
        let party = self.party_ids();
        self.world.seen_by(id, &party);
    }

    /// Every party character who has not seen person `id` hears of them (API-59).
    pub fn heard_of(&mut self, id: &str) {
        let party = self.party_ids();
        self.world.heard_by(id, &party);
    }

    /// The card `card` is shown to the party (API-59): its cast is seen, its `tells` heard
    /// of, and its cast shown the deeds the card reads.
    pub fn card_shown_to_party(&mut self, card: &str) {
        let party = self.party_ids();
        self.world.card_shown(card, &party);
    }

    fn party_ids(&self) -> Vec<String> {
        self.party.iter().map(|h| h.0.clone()).collect()
    }

    /// The ids of every place NPC.
    pub fn npc_ids(&self) -> Vec<String> {
        self.world.npcs.iter().map(|d| d.id.clone()).collect()
    }

    /// Writes back what an NPC is like as the party leaves them.
    pub fn left(&mut self, id: &str, now: NpcNow) {
        if let Some(state) = self.world.state.npcs.get_mut(id) {
            world::npcs::left(
                state,
                world::NpcLeft {
                    hp: (now.hp, now.max_hp),
                    alive: now.alive,
                    carries: world::NpcCarries {
                        coins: world::NpcCoins {
                            cp: now.coins.cp,
                            sp: now.coins.sp,
                            ep: now.coins.ep,
                            gp: now.coins.gp,
                            pp: now.coins.pp,
                        },
                        items: now
                            .items
                            .into_iter()
                            .map(|i| world::NpcItem {
                                item: i.item,
                                quantity: i.quantity,
                            })
                            .collect(),
                    },
                },
            );
        }
    }

    /// Whether `handle` may call `travel`: the owner, or any party member when an NPC owns the
    /// caravan.
    pub fn drives(&self, handle: &str) -> bool {
        let in_party = self.party.iter().any(|h| h.0 == handle);
        in_party && self.world.state.caravan.may_drive(handle, in_party)
    }

    /// Every party member who may call `travel`.
    pub fn drivers(&self) -> Vec<String> {
        self.party
            .iter()
            .filter(|h| self.drives(&h.0))
            .map(|h| h.0.clone())
            .collect()
    }

    /// The scene a caravan at `at` stands in: the place's own, else the road scene.
    pub fn scene_at(&self, at: &world::Position) -> String {
        match at {
            world::Position::At { place } => self
                .world
                .map
                .place(place)
                .and_then(|p| p.scene.clone())
                .unwrap_or_else(|| self.road_scene.clone()),
            world::Position::OnRoad { .. } => self.road_scene.clone(),
        }
    }

    /// The inn's price per person for a night, when the caravan is in a place with an inn.
    pub fn inn_here(&self) -> Option<u32> {
        match &self.world.state.at {
            world::Position::At { place } => self.world.map.place(place).and_then(|p| p.inn_cp),
            world::Position::OnRoad { .. } => None,
        }
    }

    /// Plans one leg on a copy of the world: the copy after the leg and the leg, or why not.
    /// Nothing changes until the caller keeps the copy.
    pub fn plan_leg(
        &self,
        to: Option<&str>,
        pace: Pace,
    ) -> Result<(world::World, world::Leg), nat20_api_contract::ApiError> {
        let mut next = self.world.clone();
        // A party member at half Speed or less forces a Slow pace (SRD 5.2.1, Slower
        // Travelers). Nothing out of combat halves Speed until exhaustion (ENG-29).
        let leg = next
            .travel(to, from_pace(pace), false)
            .map_err(travel_error)?;
        Ok((next, leg))
    }

    /// The leg as the wire tells it, with the world already moved on.
    pub fn leg_view(&self, actor: &str, leg: &world::Leg) -> LegView {
        LegView {
            actor: Handle(actor.to_owned()),
            road: leg.road.clone(),
            pace: to_pace(leg.pace),
            miles: leg.miles,
            minutes: leg.minutes,
            arrived: leg.arrived,
            at: self.position(),
        }
    }

    /// Who sits at the table for a card: the owner, the Blades who can speak (party members
    /// `up`, less a player owner), and the human's seat.
    pub fn table(&self, up: impl Fn(&str) -> bool) -> world::Table {
        let owner = self.world.state.caravan.owner.clone();
        let blades = self
            .party
            .iter()
            .filter(|h| !matches!(&owner, world::Owner::Player(o) if *o == h.0))
            .filter(|h| up(&h.0))
            .map(|h| h.0.clone())
            .collect();
        world::Table {
            owner,
            blades,
            tie_breaker: self.human.clone(),
            owner_dead: self.world.owner_dead(),
        }
    }

    /// Whom a card is put to now: a caravan card is a Blade card once the NPC owner is dead
    /// (ENG-49, rule M2).
    pub fn target_now(&self, card: &world::Card) -> CardTarget {
        if card.target == world::Target::Caravan && self.world.owner_dead() {
            CardTarget::Blades
        } else {
            target(card.target)
        }
    }

    /// An offered card, as the DM sees it (API-53): the choices it would offer with the
    /// deeds the world remembers now.
    pub fn offered_card(&self, id: &str) -> Option<OfferedCard> {
        let card = self.world.deck.card(id)?;
        let offers = world::PendingCard {
            card: card.id.clone(),
            choices: world::Deck::offer_ids(card, &self.world.deeds_now()),
            said: Default::default(),
            own_move: None,
            fell: Vec::new(),
        };
        Some(OfferedCard {
            id: card.id.clone(),
            zone: card.zone.clone(),
            target: self.target_now(card),
            text: card.text.clone(),
            choices: choices_dm(card, Some(&offers)),
            note: card.note.clone(),
            scout: card.scout.map(scout_skill),
            reads: reads(card, Some(&offers), &self.world.state.deeds),
            cast: card.cast.clone(),
            tells: card.tells.clone(),
        })
    }

    /// The card on the table as `card_shown` logs it (AGT-91): its zone, when it came, the
    /// deeds it reads and the forewarned choice the scout's look opened. None with no card
    /// on the table.
    pub fn card_shown(&self) -> Option<EventKind> {
        let pending = self.world.state.deck.pending.as_ref()?;
        let card = self.world.deck.card(&pending.card)?;
        let forewarned = card
            .choices
            .iter()
            .find(|c| {
                pending.offers(&c.id)
                    && c.if_deeds
                        .as_ref()
                        .is_some_and(|d| d.ids().iter().any(|id| id == world::SCOUTED))
            })
            .map(|c| c.id.clone());
        Some(EventKind::CardShown {
            card: card.id.clone(),
            zone: card.zone.clone(),
            when: match card.when {
                world::When::Road => CardWhen::Road,
                world::When::Night => CardWhen::Night,
                world::When::Arrival => CardWhen::Arrival,
            },
            reads: reads(card, Some(pending), &self.world.state.deeds),
            forewarned,
        })
    }

    /// The card on the table, as the DM sees it.
    fn card_view(&self, table: &world::Table) -> Option<CardDm> {
        let pending = self.world.state.deck.pending.as_ref()?;
        let card = self.world.deck.card(&pending.card)?;
        Some(CardDm {
            id: card.id.clone(),
            zone: card.zone.clone(),
            target: self.target_now(card),
            text: card.text.clone(),
            choices: choices_dm(card, Some(pending)),
            said: pending
                .said
                .iter()
                .map(|(actor, choice)| CardSaid {
                    actor: Handle(actor.clone()),
                    choice: choice.clone(),
                })
                .collect(),
            waiting_for: table
                .blades
                .iter()
                .filter(|b| !pending.said.contains_key(*b))
                .map(|b| Handle(b.clone()))
                .collect(),
            note: card.note.clone(),
            scout: card.scout.map(scout_skill),
            own_move: pending.own_move.as_ref().map(|mv| {
                let (ability, skill) =
                    parse_check(&mv.ability, &mv.skill).expect("checked when it arrived");
                OwnMoveDm {
                    actor: Handle(mv.actor.clone()),
                    ability,
                    skill,
                    dc: u8::try_from(mv.dc).unwrap_or(u8::MAX),
                    success: mv.success.clone(),
                    failure: mv.failure.clone(),
                }
            }),
            cast: card.cast.clone(),
            tells: card.tells.clone(),
        })
    }

    /// How long each road out of the caravan's place takes, by road id (API-49).
    pub fn reach(&self) -> std::collections::BTreeMap<String, ReachView> {
        self.world
            .reach()
            .into_iter()
            .map(|r| {
                (
                    r.road,
                    ReachView {
                        pace: to_pace(r.pace),
                        minutes: r.minutes,
                        nights: r.nights,
                        arrives: clock_view(r.arrives),
                    },
                )
            })
            .collect()
    }

    /// The route to the escort's destination while the contract is under way (API-49).
    pub fn trip(&self) -> Option<TripView> {
        if self.world.state.escort.as_ref().is_some_and(|e| e.done) {
            return None;
        }
        self.world.trip().map(|t| TripView {
            legs: t
                .legs
                .into_iter()
                .map(|l| TripLegView {
                    road: l.road,
                    to: l.to,
                    pace: to_pace(l.pace),
                    miles: l.miles,
                    minutes: l.minutes,
                    nights: l.nights,
                    arrives: clock_view(l.arrives),
                })
                .collect(),
            complete: t.complete,
        })
    }

    /// The world as the DM sees it; `up` tells which party members can speak on a card.
    #[expect(clippy::too_many_lines, reason = "older than the limit, decision 0160")]
    pub fn dm_view(&self, up: impl Fn(&str) -> bool) -> WorldDm {
        let table = self.table(up);
        let w = &self.world;
        let state = &w.state;
        WorldDm {
            clock: clock_view(state.clock),
            at: self.position(),
            today: MilesToday {
                fast: w.miles_left_today(world::Pace::Fast),
                normal: w.miles_left_today(world::Pace::Normal),
                slow: w.miles_left_today(world::Pace::Slow),
            },
            places: w
                .map
                .places
                .iter()
                .map(|p| PlaceDm {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    kind: p.kind.clone(),
                    market: p.market,
                    inn_cp: p.inn_cp,
                    discovered: state.discovered.contains(&p.id),
                    scene: p.scene.clone().unwrap_or_else(|| self.road_scene.clone()),
                })
                .collect(),
            roads: w
                .map
                .roads
                .iter()
                .map(|r| RoadDm {
                    id: r.id.clone(),
                    from: r.from.clone(),
                    to: r.to.clone(),
                    miles: r.miles,
                    terrain: terrain(r.terrain),
                    good_road: r.good_road,
                    max_pace: to_pace(r.max_pace()),
                    zone: r.zone.clone(),
                })
                .collect(),
            caravan: CaravanView {
                owner: state.caravan.owner.to_string(),
                wagons: state
                    .caravan
                    .wagons
                    .iter()
                    .map(|wagon| WagonView {
                        n: wagon.n,
                        vehicle: wagon.vehicle.clone(),
                        limit_lb: wagon.limit_lb(),
                        load_lb: wagon.load_lb(&w.goods).unwrap_or(0),
                        cargo: wagon
                            .cargo
                            .iter()
                            .map(|(good, quantity)| {
                                let known = w.goods.get(good);
                                CargoView {
                                    good: good.clone(),
                                    name: known.map_or_else(|| good.clone(), |g| g.name.clone()),
                                    quantity: *quantity,
                                    weight_lb: known
                                        .map_or(0, |g| g.weight_lb.saturating_mul(*quantity)),
                                }
                            })
                            .collect(),
                    })
                    .collect(),
            },
            route: match state.caravan.owner {
                world::Owner::Npc(_) => w.route.clone(),
                world::Owner::Player(_) => Vec::new(),
            },
            card: self.card_view(&table),
            offered: state
                .deck
                .offered
                .iter()
                .filter_map(|id| self.offered_card(id))
                .collect(),
            scout: state.scout.clone().map(Handle),
            deeds: state
                .deeds
                .iter()
                .map(|(id, d)| DeedDm {
                    deed: id.clone(),
                    by: d.by.iter().cloned().map(Handle).collect(),
                    day: d.day,
                    contract: d.contract,
                    saw: d.saw.clone(),
                })
                .collect(),
            escort: self.escort_view().map(|contract| EscortDm {
                contract,
                purse_cp: state.escort.as_ref().map_or(0, |e| e.purse_cp),
            }),
            npcs: w
                .npcs
                .iter()
                .filter_map(|d| {
                    let s = state.npcs.get(&d.id)?;
                    Some(NpcDm {
                        id: d.id.clone(),
                        name: d.name.clone(),
                        names: d.names.clone(),
                        look: d.look.clone(),
                        heard: d.heard.clone(),
                        people: d.people.clone(),
                        remembers: d
                            .remembers
                            .iter()
                            .map(|r| NpcRemembers {
                                deed: r.deed.clone(),
                                you: r.you.clone(),
                                company: r.company.clone(),
                            })
                            .collect(),
                        place: d.place.clone(),
                        anchor: d.anchor.clone(),
                        monster: d.monster.clone(),
                        attitude: match s.attitude {
                            world::Attitude::Friendly => NpcAttitude::Friendly,
                            world::Attitude::Indifferent => NpcAttitude::Indifferent,
                            world::Attitude::Hostile => NpcAttitude::Hostile,
                        },
                        alive: s.alive,
                        met: s.met,
                        hp: s.hp,
                        notes: d.notes.clone(),
                        seen: s
                            .seen
                            .iter()
                            .map(|(by, place)| NpcSeen {
                                by: Handle(by.clone()),
                                place: place.clone(),
                            })
                            .collect(),
                        heard_by: s.heard.iter().cloned().map(Handle).collect(),
                    })
                })
                .collect(),
            peoples: w
                .peoples
                .iter()
                .map(|p| PeopleView {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    line: p.line.clone(),
                })
                .collect(),
        }
    }

    fn position(&self) -> WorldPosition {
        match &self.world.state.at {
            world::Position::At { place } => WorldPosition::At {
                place: place.clone(),
            },
            world::Position::OnRoad {
                road,
                toward,
                miles_left,
            } => {
                let came_from = self
                    .world
                    .map
                    .road(road)
                    .and_then(|r| r.other_end(toward))
                    .unwrap_or_default()
                    .to_owned();
                WorldPosition::OnRoad {
                    road: road.clone(),
                    came_from,
                    miles_left: *miles_left,
                }
            }
        }
    }
}

/// A place NPC to place on arrival (API-48).
#[derive(Debug, Clone)]
pub struct NpcPlacement {
    /// The id, used as the creature's handle
    pub id: String,
    /// The stat block
    pub monster: String,
    /// The side of a fight they stand on
    pub side: Side,
    /// The anchor they stand at
    pub anchor: String,
    /// The name players read
    pub name: String,
    /// What they carry now
    pub carries: Carries,
    /// Hit Points the party left them with; none is full
    pub hp: Option<u32>,
}

/// One who joins a card's wagon fight (ENG-48, rule A2).
#[derive(Debug, Clone)]
pub enum WagonAlly {
    /// A team animal of wagon `wagon`; its stat block is `animal`
    Animal { wagon: u32, animal: String },
    /// A company entry that is an animal, under its entry id
    Beast {
        id: String,
        monster: String,
        name: Option<String>,
        at: Option<String>,
        hurt: bool,
    },
    /// A roster person: a company entry, or the NPC owner (`owner`)
    Person {
        person: NpcPlacement,
        at: Option<String>,
        hurt: bool,
        owner: bool,
    },
}

/// Reads a scene a journey can load; any reason it can't be read is the campaign's `bad_scene`.
fn read_scene(
    data_dir: &Path,
    id: &str,
) -> Result<nat20_api_contract::SceneFile, nat20_api_contract::ApiError> {
    scene::read(data_dir, id).map_err(|e| nat20_api_contract::ApiError {
        code: ErrorCode::BadScene,
        ..e
    })
}

fn carries_wire(c: &world::NpcCarries) -> Carries {
    Carries {
        coins: Coins {
            cp: c.coins.cp,
            sp: c.coins.sp,
            ep: c.coins.ep,
            gp: c.coins.gp,
            pp: c.coins.pp,
        },
        items: c
            .items
            .iter()
            .map(|i| CarriedItem {
                item: i.item.clone(),
                quantity: i.quantity,
            })
            .collect(),
    }
}

/// The world's deck: every `deck/*.json`, files in name order; none is an empty deck.
fn read_deck(dir: &Path) -> Result<world::Deck, nat20_api_contract::ApiError> {
    let deck_dir = dir.join("deck");
    // Only a world with no deck directory has no cards; any other failure to read it is the
    // campaign's, never a silently smaller deck.
    let unreadable = |e: std::io::Error| {
        bad(format!(
            "The deck {} does not read: {e}.",
            deck_dir.display()
        ))
    };
    let entries = match std::fs::read_dir(&deck_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(world::Deck::default()),
        Err(e) => return Err(unreadable(e)),
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let path = entry.map_err(unreadable)?.path();
        if path.extension().is_some_and(|x| x == "json") {
            paths.push(path);
        }
    }
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        files.push(read_json::<world::DeckFile>(&path, "deck file")?);
    }
    Ok(world::Deck::from_files(files))
}

/// What the world crate can't check on a card: abilities and skills (the skill's own
/// ability), stat blocks and goods.
fn check_effects(
    deck: &world::Deck,
    goods: &world::Goods,
) -> Result<(), nat20_api_contract::ApiError> {
    for card in &deck.cards {
        for effect in world::Deck::effects(card) {
            let problem = match effect {
                world::Effect::Check { ability, skill, .. } => match parse_check(ability, skill) {
                    Some((a, s)) if crate::adapter::sheet::skill_fits(a, s) => None,
                    Some(_) => Some(format!("{skill} is not a {ability} check")),
                    None => Some(format!("{ability} / {skill} is not an ability and a skill")),
                },
                world::Effect::Fight { monsters, .. } => monsters
                    .iter()
                    .find_map(|m| crate::adapter::monster::check(m.stat()).err()),
                world::Effect::Cargo { good, .. } if goods.get(good).is_none() => {
                    Some(format!("there is no good {good}"))
                }
                _ => None,
            };
            if let Some(problem) = problem {
                return Err(bad(format!("Deck card {}: {problem}.", card.id)));
            }
        }
    }
    Ok(())
}

/// A card check's ability and skill as wire values.
pub fn parse_check(ability: &str, skill: &str) -> Option<(Ability, Skill)> {
    let ability = serde_json::from_value(serde_json::Value::String(ability.to_owned())).ok()?;
    let skill = serde_json::from_value(serde_json::Value::String(skill.to_owned())).ok()?;
    Some((ability, skill))
}

/// The skill a card is scouted with, on the wire (API-54).
pub fn scout_skill(skill: world::ScoutSkill) -> Skill {
    match skill {
        world::ScoutSkill::Perception => Skill::Perception,
        world::ScoutSkill::Survival => Skill::Survival,
    }
}

/// How a card was decided, on the wire.
pub fn decided(decided: world::Decided) -> CardDecided {
    match decided {
        world::Decided::Owner => CardDecided::Owner,
        world::Decided::Majority => CardDecided::Majority,
        world::Decided::Tie => CardDecided::Tie,
        world::Decided::OwnerInsists => CardDecided::OwnerInsists,
        world::Decided::Default => CardDecided::Default,
    }
}

/// A card's target, on the wire.
pub fn target(target: world::Target) -> CardTarget {
    match target {
        world::Target::Caravan => CardTarget::Caravan,
        world::Target::Blades => CardTarget::Blades,
    }
}

/// A card's choices on the wire: the ones offered when it went on the table, else all.
pub fn choices(card: &world::Card, pending: Option<&world::PendingCard>) -> Vec<CardChoiceView> {
    card.choices
        .iter()
        .filter(|c| pending.is_none_or(|p| p.offers(&c.id)))
        .map(|c| CardChoiceView {
            id: c.id.clone(),
            text: c.text.clone(),
        })
        .collect()
}

/// A card's choices as the DM sees them (API-55): the offered ones, else all, with the customs
/// each keeps or breaks.
pub fn choices_dm(card: &world::Card, pending: Option<&world::PendingCard>) -> Vec<CardChoiceDm> {
    card.choices
        .iter()
        .filter(|c| pending.is_none_or(|p| p.offers(&c.id)))
        .map(|c| CardChoiceDm {
            id: c.id.clone(),
            text: c.text.clone(),
            keeps: c.keeps.clone(),
            breaks: c.breaks.clone(),
        })
        // A seat's own move, last, in its own words (API-56), until it falls (decision 0079).
        .chain(
            pending
                .and_then(|p| p.own_move.as_ref())
                .filter(|mv| !mv.spent)
                .map(|mv| CardChoiceDm {
                    id: world::OWN_MOVE.to_owned(),
                    text: mv.text.clone(),
                    keeps: Vec::new(),
                    breaks: Vec::new(),
                }),
        )
        .collect()
}

/// The remembered deeds a card reads (AGT-91): the ones its `if` names, then the ones an
/// offered choice's `if` names, each once, never the scout's one-draw `scouted`.
pub fn reads(
    card: &world::Card,
    pending: Option<&world::PendingCard>,
    deeds: &world::DeedBook,
) -> Vec<DeedDm> {
    let mut out: Vec<DeedDm> = Vec::new();
    let named = card.if_deeds.iter().chain(
        card.choices
            .iter()
            .filter(|c| pending.is_none_or(|p| p.offers(&c.id)))
            .flat_map(|c| c.if_deeds.iter()),
    );
    for id in named.flat_map(world::Deeds::ids) {
        if id == world::SCOUTED || out.iter().any(|d| d.deed == *id) {
            continue;
        }
        if let Some(d) = deeds.get(id) {
            out.push(DeedDm {
                deed: id.clone(),
                by: d.by.iter().cloned().map(Handle).collect(),
                day: d.day,
                contract: d.contract,
                saw: d.saw.clone(),
            });
        }
    }
    out
}

/// The hour a site session's world stands at: a pack with no campaign names none.
const SITE_HOUR: u32 = 8;

/// The world memory of a session played at a site, for a pack with no campaign (ENG-44,
/// decision 0075): its scene deeds go here, and `save_roster` saves it with no contract part.
/// Its clock does not move during the session.
#[derive(Debug, Clone)]
pub struct SiteWorld {
    /// The world map's id.
    pub map: String,
    /// The place on it where the pack is played and the party is left.
    pub place: String,
    /// The memory the session writes into.
    pub memory: world::Memory,
    /// The dawns between the saved day and this one, still to pass for the party's things.
    pub dawns: u32,
    /// The places the map lets the party know from the start
    pub known: std::collections::BTreeSet<String>,
    /// The party map's margin notes, when the world has them (decision 0104)
    pub margin: Option<world::MarginFile>,
}

impl SiteWorld {
    /// The margin notes as the DM sees them (decision 0104): the party knows what the map knows
    /// from the start, the site it stands at and what the memory discovered, and the world
    /// remembers the deeds the memory holds.
    pub fn notes(&self) -> Vec<MarginNoteDm> {
        self.margin.as_ref().map_or_else(Vec::new, |m| {
            notes_dm(
                m,
                |p| self.known.contains(p) || self.memory.discovered.contains(p),
                |d| self.memory.deeds.contains_key(d),
            )
        })
    }
}

impl SiteWorld {
    /// Opens `site` on its map. A roster whose world is on the same map with no contract under
    /// way is carried: the contract count goes up by one and the day moves on by one plus the
    /// walk to the place. A contract under way is `bad_roster`; another map starts fresh.
    pub fn open(
        data_dir: &Path,
        site: &nat20_api_contract::Site,
        roster: Option<&nat20_api_contract::Roster>,
    ) -> Result<Self, nat20_api_contract::ApiError> {
        let refuse = |message: String| error(ErrorCode::BadRequest, message);
        if !scene::is_plain_name(&site.map) {
            return Err(refuse(format!(
                "The site's map {:?} is not a plain name.",
                site.map
            )));
        }
        let path = world_dir(data_dir, &site.map).join("map.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|_| refuse(format!("There is no world map {}.", site.map)))?;
        let map: world::WorldMap = serde_json::from_str(&text)
            .map_err(|e| refuse(format!("The world map {} is not valid: {e}.", site.map)))?;
        if map.place(&site.place).is_none() {
            return Err(refuse(format!(
                "The world map {} has no place {}.",
                site.map, site.place
            )));
        }
        let saved = roster
            .and_then(|r| r.world.as_ref())
            .filter(|w| w.map == site.map);
        let (mut memory, dawns) = match saved {
            None => (world::Memory::new(SITE_HOUR), 0),
            Some(saved) => {
                let state: world::SavedWorld = serde_json::from_value(saved.state.clone())
                    .map_err(|e| {
                        error(
                            ErrorCode::BadRoster,
                            format!("The roster's world does not read: {e}."),
                        )
                    })?;
                let (from, memory) = match state.resume() {
                    Ok(state) if !state.escort.as_ref().is_some_and(|e| e.done) => {
                        return Err(error(
                            ErrorCode::BadRoster,
                            match state.pack.as_deref() {
                                Some(pack) => format!(
                                    "The party is still on the road in {pack}; finish that journey first."
                                ),
                                None => {
                                    "The party is still on the road; finish that journey first."
                                        .to_string()
                                }
                            },
                        ));
                    }
                    Ok(state) => (state.at.clone(), world::SavedWorld::from(state).memory),
                    Err(memory) => {
                        let Some(place) = memory.left_at.clone() else {
                            return Err(error(
                                ErrorCode::BadRoster,
                                "The roster's world has no contract and no place the party was left at.",
                            ));
                        };
                        (world::Position::At { place }, *memory)
                    }
                };
                let (memory, trip) = memory.carried(&map, &from, &site.place, SITE_HOUR);
                (memory, trip.days + 1)
            }
        };
        // The party has been here: a roster saved from this site carries the place, so its notes
        // still show from another site of the same map (decision 0104).
        memory.discovered.insert(site.place.clone());
        let margin = read_margin(&world_dir(data_dir, &site.map), &map, &site.map)
            .map_err(|e| refuse(e.message))?;
        Ok(SiteWorld {
            map: site.map.clone(),
            place: site.place.clone(),
            memory,
            dawns,
            known: map
                .places
                .iter()
                .filter(|p| p.discovered)
                .map(|p| p.id.clone())
                .collect(),
            margin,
        })
    }
}

/// A world's `margin-notes.json`, checked against its map (decision 0104); none when the world
/// has no notes.
fn read_margin(
    dir: &Path,
    map: &world::WorldMap,
    id: &str,
) -> Result<Option<world::MarginFile>, nat20_api_contract::ApiError> {
    let file = dir.join("margin-notes.json");
    if !file.exists() {
        return Ok(None);
    }
    let margin: world::MarginFile = read_json(&file, "margin notes file")?;
    margin
        .validate(map)
        .map_err(|e| bad(format!("The world {id}'s margin notes: {e}.")))?;
    Ok(Some(margin))
}

/// Every margin note as the DM sees it, with whether it shows and is struck for a party that
/// has `discovered` these places and whose world `remembered` these deeds (decision 0104).
fn notes_dm(
    margin: &world::MarginFile,
    discovered: impl Fn(&str) -> bool,
    remembered: impl Fn(&str) -> bool,
) -> Vec<MarginNoteDm> {
    margin
        .shown(discovered, remembered)
        .into_iter()
        .map(|s| MarginNoteDm {
            id: s.note.id.clone(),
            hand: match s.note.hand {
                world::Hand::Stranger => NoteHand::Stranger,
                world::Hand::Company => NoteHand::Company,
            },
            sheet: match s.note.sheet {
                world::Sheet::Area => MapSheet::Area,
                world::Sheet::Region => MapSheet::Region,
            },
            drawing: s.note.drawing,
            lines: s.note.en.clone(),
            show: s.note.show.clone(),
            when: s.note.when.clone(),
            over: s.note.over.clone(),
            check: s.note.check.clone(),
            shows: s.shows,
            struck: s.struck,
        })
        .collect()
}

/// `<pack>/worlds/<id>` when the pack carries its world, else the shared worlds directory.
fn world_dir(data_dir: &Path, id: &str) -> PathBuf {
    let own = data_dir.join("worlds").join(id);
    if own.is_dir() {
        own
    } else {
        paths::worlds_dir().join(id)
    }
}

fn read_json<T: DeserializeOwned>(
    path: &Path,
    what: &str,
) -> Result<T, nat20_api_contract::ApiError> {
    let text = std::fs::read_to_string(path)
        .map_err(|_| bad(format!("There is no {what} at {}.", path.display())))?;
    serde_json::from_str(&text).map_err(|e| bad(format!("The {what} is not valid: {e}.")))
}

fn bad(message: String) -> nat20_api_contract::ApiError {
    error(ErrorCode::BadScene, message)
}

fn travel_error(e: world::TravelError) -> nat20_api_contract::ApiError {
    match e {
        world::TravelError::NoRoad { to } => rejected(
            RejectReason::NoRoad,
            format!("No road from here leads to {to}."),
        ),
        world::TravelError::RouteDone => rejected(
            RejectReason::NoRoad,
            "The caravan's route has no next place from here.",
        ),
        world::TravelError::NeedDestination => error(
            ErrorCode::BadRequest,
            "Say where the caravan goes: a place or road id as `to`.",
        ),
        world::TravelError::PaceTooFast { max } => rejected(
            RejectReason::PaceTooFast,
            format!("The fastest pace here is {}.", pace_name(to_pace(max))),
        ),
        world::TravelError::DayOver => rejected(
            RejectReason::DayOver,
            "The day's travel is spent; the caravan goes on after a night's rest.",
        ),
        world::TravelError::Caravan(world::CaravanError::Overloaded {
            wagon,
            load_lb,
            limit_lb,
        }) => rejected(
            RejectReason::Overloaded,
            format!("Wagon {wagon} carries {load_lb} lb, over its {limit_lb} lb; it cannot move."),
        ),
        world::TravelError::Caravan(other) => error(ErrorCode::Internal, other.to_string()),
    }
}

fn pace_name(pace: Pace) -> &'static str {
    match pace {
        Pace::Fast => "fast",
        Pace::Normal => "normal",
        Pace::Slow => "slow",
    }
}

fn to_pace(pace: world::Pace) -> Pace {
    match pace {
        world::Pace::Fast => Pace::Fast,
        world::Pace::Normal => Pace::Normal,
        world::Pace::Slow => Pace::Slow,
    }
}

fn from_pace(pace: Pace) -> world::Pace {
    match pace {
        Pace::Fast => world::Pace::Fast,
        Pace::Normal => world::Pace::Normal,
        Pace::Slow => world::Pace::Slow,
    }
}

fn terrain(t: world::Terrain) -> Terrain {
    match t {
        world::Terrain::Arctic => Terrain::Arctic,
        world::Terrain::Coastal => Terrain::Coastal,
        world::Terrain::Desert => Terrain::Desert,
        world::Terrain::Forest => Terrain::Forest,
        world::Terrain::Grassland => Terrain::Grassland,
        world::Terrain::Hill => Terrain::Hill,
        world::Terrain::Mountain => Terrain::Mountain,
        world::Terrain::Swamp => Terrain::Swamp,
        world::Terrain::Underdark => Terrain::Underdark,
        world::Terrain::Urban => Terrain::Urban,
    }
}

pub(crate) fn clock_view(clock: world::Clock) -> ClockView {
    ClockView {
        day: clock.day,
        hour: clock.hour(),
        minute: clock.minute % 60,
        watch: match clock.watch() {
            world::Watch::SmallHours => Watch::SmallHours,
            world::Watch::Dawn => Watch::Dawn,
            world::Watch::Morning => Watch::Morning,
            world::Watch::Afternoon => Watch::Afternoon,
            world::Watch::Evening => Watch::Evening,
            world::Watch::Night => Watch::Night,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every deck in the repository names abilities with their own skills, stat blocks core
    /// knows and goods its world lists (MAP-6): what the world crate can't check.
    #[test]
    fn every_world_deck_names_known_rules_content() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for root in [
            crate::paths::studio_root().join("worlds"),
            repo.join("crates/nat20-api-server/data/worlds"),
        ] {
            for entry in std::fs::read_dir(root).unwrap() {
                let dir = entry.unwrap().path();
                let goods: world::Goods = read_json(&dir.join("goods.json"), "goods file").unwrap();
                let deck = read_deck(&dir).unwrap();
                check_effects(&deck, &goods)
                    .unwrap_or_else(|e| panic!("{}: {}", dir.display(), e.message));
            }
        }
    }
}
