//! A scene as the party left it (API-128, trust-the-narrator design R2): written down when the
//! party leaves, and stood up again when it comes back. A save carries the same record.

use nat20_api_contract::{LeftCreature, LeftItem, LeftLife, LeftScene};
use nat20_core::{
    components::{
        effects::effect::EffectEntiyReference, health::life_state::LifeState,
        items::inventory::Inventory, time::TimeDuration,
    },
    entities::{common::EntityTemplate, item::WorldItemTemplate},
};

use super::*;

/// How long somebody knocked out lies so, counted anew when the party comes back (SRD 5.2.1,
/// Damage and Healing: a Short Rest).
const KNOCKED_OUT_SECONDS: f32 = 60.0 * 60.0;

/// A person of the story on their feet: their Hit Points, none at the maximum, and their injury.
pub struct PersonNow {
    /// Who they are, by `npc` id.
    pub npc: String,
    /// Their Hit Points; none at the maximum.
    pub hp: Option<u32>,
    /// What ails them.
    pub injury: Option<nat20_api_contract::Injury>,
}

impl Game {
    /// The people of the story who are on their feet here.
    pub fn people_now(&self) -> Vec<PersonNow> {
        let up = |c: &&SceneCreature| life_state_name(&self.engine, c.entity) == "normal";
        let people = self.scene.creatures.iter().filter(up);
        people
            .filter_map(|c| {
                let (hp, max, _) = hit_points(&self.engine, c.entity);
                Some(PersonNow {
                    npc: c.npc.clone()?,
                    hp: (hp < max).then_some(hp),
                    injury: conditions::injury(&self.engine, c.entity),
                })
            })
            .collect()
    }

    /// The scene as a `load_scene` with this `party` leaves it: everyone but those who go along
    /// and the captives in `released`, who were let go.
    pub fn as_left(&self, party: &[Handle], released: &[Handle]) -> LeftScene {
        let gone = |c: &&SceneCreature| party.iter().chain(released).any(|h| h.0 == c.handle);
        let sorted = |ids: &mut dyn Iterator<Item = &String>| {
            let mut ids: Vec<String> = ids.cloned().collect();
            ids.sort();
            ids
        };
        let written = |id: &&String| !self.scene.own_fights.contains(*id);
        LeftScene {
            scene_id: self.scene.id.clone(),
            creatures: self
                .scene
                .creatures
                .iter()
                .filter(|c| !gone(c))
                .filter_map(|c| self.creature_as_left(c))
                .collect(),
            ground: self
                .ground_items()
                .into_iter()
                .map(|lies| LeftItem {
                    handle: lies.handle,
                    item: lies.item,
                    at: lies.position_ft,
                })
                .collect(),
            checks: sorted(&mut self.scene.attempted.iter()),
            fights: sorted(&mut self.scene.fought.iter().filter(written)),
            spawns: sorted(&mut self.scene.placed.iter()),
            // Which endings were reached and what was carried here is the session's to say.
            endings: Vec::new(),
            carried: Vec::new(),
        }
    }

    /// The checks of `scene`, and the hazards they set off, work here from now on (API-129).
    /// A check of the same id is this scene's own, and stays.
    pub fn take_in(&mut self, scene: &SceneFile) {
        crate::scene::take_in(&mut self.scene.checks, &mut self.scene.hazards, scene);
    }

    /// The hazards a check here can set off.
    pub fn hazards(&self) -> &[nat20_api_contract::Hazard] {
        &self.scene.hazards
    }

    /// The checks in `ids` were rolled before, in a scene this one was carried into.
    pub fn rolled_before(&mut self, ids: &[String]) {
        let known = |id: &&String| self.scene.checks.iter().any(|c| c.id == **id);
        let rolled: Vec<String> = ids.iter().filter(known).cloned().collect();
        self.scene.attempted.extend(rolled);
    }

    /// The scene the party came back to as it stands now, `was` the record of their last visit:
    /// without the party and those it carried `along`, unless the record had them here. A fight
    /// that still runs was not fought to its end, so it can start again.
    pub fn as_it_stands(&self, was: &LeftScene, along: &[Handle]) -> LeftScene {
        let stayed =
            |c: &SceneCreature| was.creatures.iter().any(|w| w.placed.handle.0 == c.handle);
        let came = |c: &&SceneCreature| {
            (c.side == Side::Party || along.iter().any(|h| h.0 == c.handle)) && !stayed(c)
        };
        let party = self.scene.creatures.iter().filter(came);
        let party: Vec<Handle> = party.map(|c| Handle(c.handle.clone())).collect();
        let mut now = self.as_left(&party, &[]);
        if self.encounter.is_some() {
            now.fights
                .retain(|id| Some(id) != self.scene_encounter.as_ref());
        }
        now
    }

    /// One creature as it is now; none for one that stands nowhere.
    fn creature_as_left(&self, c: &SceneCreature) -> Option<LeftCreature> {
        let world = &self.engine.world;
        let feet = systems::geometry::get_foot_position(world, c.entity)?;
        let (hp, max, _) = hit_points(&self.engine, c.entity);
        let life = match life_state_name(&self.engine, c.entity) {
            "normal" => LeftLife::Up,
            "knocked_out" => LeftLife::KnockedOut,
            "dead" => LeftLife::Dead,
            _ => LeftLife::Down,
        };
        let name = world.get::<&Name>(c.entity).ok().map(|n| n.to_string());
        let block = c.monster.as_deref().and_then(monster::display_name);
        Some(LeftCreature {
            placed: nat20_api_contract::SceneCreature {
                handle: Handle(c.handle.clone()),
                pregen: c.pregen.clone(),
                monster: c.monster.clone(),
                side: c.side,
                control: c.control,
                at: Placement::Point {
                    point: from_core_point(feet),
                },
                carries: None,
                npc: c.npc.clone(),
                stays: c.stays,
                hurt: None,
                bound: conditions::binding(&self.engine, c.entity, &self.scene.handles),
                with: None,
            },
            name: name.filter(|name| c.monster.is_some() && block.as_ref() != Some(name)),
            hp: (life == LeftLife::Up && hp < max).then_some(hp),
            life,
            injury: conditions::injury(&self.engine, c.entity),
            equipment: roster::gear(&self.engine, c.entity),
            purse: goods::purse(&self.engine, c.entity).coins,
            yielded: self.yielded.contains(&c.entity),
            unmoved: self.unmoved_by(c.entity),
            xp_paid: self.paid_by(c),
            character: self.saved(c),
        })
    }

    /// Gives the creatures just spawned from the record `left` what it says of them. The scene
    /// is theirs already. Whoever came with the `party` is who they are now, whatever an earlier
    /// visit says of them. Nothing of it is news, so nothing is logged.
    pub(super) fn stand_as_left(&mut self, left: &LeftScene, party: &[Handle]) {
        let stayed = |was: &&LeftCreature| !party.contains(&was.placed.handle);
        for was in left.creatures.iter().filter(stayed) {
            let Ok(entity) = self.entity(&was.placed.handle.0) else {
                continue;
            };
            if let Some(name) = &was.name {
                let _ = self.engine.world.insert_one(entity, Name::new(name));
            }
            if was.character.is_none() {
                self.hand_back(entity, was);
            } else {
                // The record they were built from has the picks they made in this session.
                self.history.remove(&was.placed.handle.0);
            }
            if let Some(injury) = was.injury {
                lay_injury(&mut self.engine, entity, injury);
            }
            self.lie_or_stand(entity, was);
            if was.yielded {
                self.yielded.insert(entity);
            }
            self.scene
                .unmoved
                .extend(was.unmoved.iter().map(|skill| (entity, *skill)));
            self.keep_paid(entity, was.placed.npc.as_deref(), was.xp_paid);
            self.hp.insert(entity, hit_points(&self.engine, entity));
            self.known_hurt(entity);
        }
        for lies in &left.ground {
            self.lay_down(lies);
        }
        let known = |id: &&String| self.scene.checks.iter().any(|c| c.id == **id);
        self.scene.attempted = left.checks.iter().filter(known).cloned().collect();
        self.scene.fought = left.fights.iter().cloned().collect();
        self.scene.placed = left.spawns.iter().cloned().collect();
        self.global_seen = self.engine.event_log.events.len();
    }

    /// Everything the creature had, in place of what its stat block gives.
    fn hand_back(&mut self, entity: Entity, was: &LeftCreature) {
        for (slot, _) in roster::ROSTER_SLOTS {
            let _ = systems::loadout::unequip(&mut self.engine, entity, &slot);
        }
        goods::ensure_inventory(&mut self.engine, entity);
        if let Ok(mut inventory) = self.engine.world.get::<&mut Inventory>(entity) {
            *inventory = Inventory::new();
        }
        if let Err(why) = pregen::give(&mut self.engine, entity, &was.equipment) {
            crate::log::log_line!(
                "{} came back without its things: {why}",
                was.placed.handle.0
            );
        }
        systems::inventory::add_money(&mut self.engine.world, entity, goods::monetary(&was.purse));
    }

    /// On its feet with the Hit Points it had, or down, or dead.
    fn lie_or_stand(&mut self, entity: Entity, was: &LeftCreature) {
        match was.life {
            LeftLife::Up => {
                if let Some(hp) = was.hp {
                    systems::health::restore(&mut self.engine.world, entity, hp);
                }
            }
            LeftLife::KnockedOut => {
                systems::health::restore(&mut self.engine.world, entity, 1);
                systems::effects::add_effect_template(
                    &mut self.engine,
                    entity,
                    entity,
                    ModifierSource::Custom("Knocked out".into()),
                    &EffectInstanceTemplate {
                        effect_id: systems::knock_out::knocked_out(),
                        lifetime: EffectLifetimeTemplate::TurnBoundary {
                            entity: EffectEntiyReference::Target,
                            boundary: TurnBoundary::End,
                            duration: TimeDuration::from_seconds(KNOCKED_OUT_SECONDS),
                        },
                        end_condition: None,
                        grapple: None,
                    },
                    None,
                    ActionConditionResolution::Unconditional,
                );
            }
            LeftLife::Down => {
                let max = hit_points(&self.engine, entity).1;
                let _ = self
                    .engine
                    .world
                    .insert(entity, (HitPoints::with_current(0, max), LifeState::Stable));
            }
            LeftLife::Dead => systems::health::die(&mut self.engine, entity, None),
        }
    }

    /// An item that lay there lies there.
    fn lay_down(&mut self, lies: &LeftItem) {
        let Ok(item) = goods::core_item_id(&lies.item) else {
            return;
        };
        let template = WorldItemTemplate {
            item: item.clone(),
            position: to_core_point(lies.at),
        };
        let Ok(entity) = template.spawn(&mut self.engine, None);
        self.scene.ground.push(ground::GroundEntry {
            handle: lies.handle.0.clone(),
            entity,
            item,
        });
    }
}
