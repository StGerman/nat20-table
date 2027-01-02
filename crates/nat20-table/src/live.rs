//! A live game of an adventure (CON-54, design §7.4): the pack read whole, its engine, the model
//! Narrator and model AI players, and the human's seat, played to its end on the table loop. What
//! the TS table's `game/src/play/full.ts` does, less what the Rust table leaves out: Russian seat
//! names, the people book's Russian lines, and the run record's profile and the settings past the
//! pack, seed, models and efforts. A phone at the human's seat sees the place's picture, painted
//! plan and chapter page, and the party's map, as the TS table's web seat does.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use indexmap::IndexMap;
use nat20_api_contract::{BestiaryEntry, Command, CommandResult, Handle, State};
use nat20_runtime::UsageLog;
use nat20_seat_contract::admin::TableSeats;
use nat20_seat_contract::{Language, NarratorVoice};
use serde_json::{Value, json};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::agent_wire::{AgentWire, effort_name};
use crate::agents::dm::{ModelDm, ModelDmConfig};
use crate::agents::player::{Human, ModelPlayer, ModelPlayerConfig, Speech, card_name};
use crate::agents::{PlayerAgent, Seat};
use crate::engine::GameEngine;
use crate::guards;
use crate::pack::adventure::{Adventure, Npc, Scene, SeatKind};
use crate::pack::campaign::{CampaignPack, read_campaign};
use crate::pack::characters;
use crate::pack::read::{PackText, read_pack_seated, skeleton_file};
use crate::pack::read_json;
use crate::people::Stand;
use crate::prompts::{PromptName, Prompts};
use crate::roster::{Party, RosterRecord};
use crate::run_record::{
    self, CampaignRecord, EngineLogFile, RUN_FORMAT, RunRecord, SceneRecord, Seats,
};
use crate::save::{ENGINE_LOG, Save, SceneSave};
use crate::scripted::{RoadDm, ScriptedPlayer, ScriptedPlayerPolicy};
use crate::seat::{Minds, Past, SeatHandle};
use crate::seat_lines::{PackPerson, PartyPerson, PeopleBook, SeatNames};
use crate::state::{About, GameState, StopKind, TableEngine, TableOptions, write_out};
use crate::suggest::{Suggester, SuggesterConfig};
use crate::table_loop::{
    CampaignLoop, LoopOptions, NoNext, OnNight, Ready, RunReport, SceneTime, TableLoop, Then,
};
use crate::tools::{Road, TextSceneTerms};
use crate::transcript::RecordKind;

/// The model of an all-AI table, and of the arrivals clerk.
pub const MODEL: &str = "gpt-6.1-terra";

/// The model of every agent when a human is at the table (decision 0172): the Narrator, the AI
/// players and the suggested moves. A token of it costs twice [`MODEL`]'s, so an all-AI table
/// stays on [`MODEL`].
pub const HUMAN_TABLE_MODEL: &str = "gpt-6.2-sol";

/// How a live game is played: the TS table's `full.ts` defaults.
#[derive(Debug, Clone)]
pub struct LiveOptions {
    /// The Narrator's model and effort.
    pub dm: (String, String),
    /// The AI players' model and effort.
    pub players: (String, String),
    /// The model and effort that suggest three moves to the human at an open question (AGT-181);
    /// nobody does when absent, as at an all-AI table.
    pub suggest: Option<(String, String)>,
    /// The run stops once it has played this long; none when zero. An all-AI run plays from its
    /// start to its end. A human's table plays only while it isn't waiting on them
    /// ([`SeatHandle::idle`], AGT-196).
    pub time_limit: Duration,
    /// Quiet rounds before an all-AI run stops as stalled; none when zero.
    pub stall_rounds: u32,
    /// Decisions before the run stops.
    pub max_steps: u64,
    /// The engine's seed; a fresh one when absent.
    pub seed: Option<u32>,
    /// The saved party the run plays and saves (API-45); the pack's own characters, saved
    /// nowhere, when absent.
    pub party: Option<Party>,
    /// The run's language (CON-82): the agents' prompts name it, and the seat's words follow it.
    pub language: Language,
    /// The story in the run's folder goes on from this save of it (CON-146); a new one when
    /// absent. The seat, when there is one, was made with [`SeatHandle::reopen`].
    pub reopen: Option<Box<Save>>,
    /// The story goes on in a new run from this save of a scene's start (CON-149).
    pub again: Option<Box<SceneSave>>,
    /// The made hero whose own saved party `party` is (CON-155), by id: a level the hero is owed
    /// is offered before the first scene opens, and the adventure the pack names as `then`
    /// follows at the same table (prologue party design H3, H5).
    pub own: Option<String>,
    /// The player's account in the cloud, for the run's record; absent at home.
    pub account: Option<String>,
}

/// Why a game failed.
#[derive(Debug)]
pub struct Failed {
    /// In a line.
    pub why: String,
    /// The save it was opened from no longer leads to where it was taken: the rules, the scenes
    /// or the heroes have changed, or a file is damaged. Its story goes on from the scene's start.
    pub outdated: bool,
    /// The adventure the seat was told follows at this table, by its title, when the run failed
    /// after that was said (CON-155): the table that ended takes it back, since nothing follows
    /// a run that failed.
    pub then: Option<String>,
}

impl Failed {
    fn outdated(why: String) -> Self {
        Failed {
            why,
            outdated: true,
            then: None,
        }
    }
}

impl From<String> for Failed {
    fn from(why: String) -> Self {
        Failed {
            why,
            outdated: false,
            then: None,
        }
    }
}

impl std::fmt::Display for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}

impl Default for LiveOptions {
    fn default() -> Self {
        LiveOptions {
            dm: (MODEL.into(), "medium".into()),
            players: (MODEL.into(), "low".into()),
            suggest: None,
            time_limit: Duration::from_secs(120 * 60),
            stall_rounds: 12,
            max_steps: 50_000,
            seed: None,
            party: None,
            language: Language::En,
            reopen: None,
            again: None,
            own: None,
            account: None,
        }
    }
}

impl LiveOptions {
    /// The models and efforts for this seat, from TS's run profiles: a phone at the table plays on
    /// `phone.json` (players low, the default) with every agent on [`HUMAN_TABLE_MODEL`] at low;
    /// an all-AI table plays on the default models and `unattended.json` (Narrator low, decision
    /// 0046; players medium, decision 0047). TS's all-AI runs played on `unattended` or `cheap`
    /// (players high); the live table has no profile flag, so an all-AI table takes `unattended`'s.
    /// A phone's table suggests moves to the human, the one side agent on without being asked for
    /// (agent harness design §3.3).
    pub fn for_seat(phone: bool) -> Self {
        let options = LiveOptions::default();
        if phone {
            return LiveOptions {
                dm: (HUMAN_TABLE_MODEL.into(), "low".into()),
                players: (HUMAN_TABLE_MODEL.into(), options.players.1.clone()),
                suggest: Some((HUMAN_TABLE_MODEL.into(), "low".into())),
                ..options
            };
        }
        LiveOptions {
            dm: (options.dm.0.clone(), "low".into()),
            players: (options.players.0.clone(), "medium".into()),
            ..options
        }
    }
}

/// Returns once the table has played for `limit`: the time `idle` holds doesn't count. With no
/// `idle`, or once the seat behind it has ended, every minute counts.
async fn played(limit: Duration, idle: Option<watch::Receiver<bool>>) {
    let mut left = limit;
    if let Some(mut idle) = idle {
        while idle.wait_for(|idle| !idle).await.is_ok() {
            let from = Instant::now();
            tokio::select! {
                () = tokio::time::sleep(left) => return,
                waits = idle.wait_for(|idle| *idle) => {
                    let over = waits.is_err();
                    left = left.saturating_sub(from.elapsed());
                    if over {
                        break;
                    }
                }
            }
        }
    }
    tokio::time::sleep(left).await;
}

/// An adventure read and cast, before anything starts: what the server checks a new table by.
pub struct Cast {
    /// The table's checkout its prompts were read from (`run.json` checks it).
    pub repo: PathBuf,
    /// The pack's folder.
    pub dir: PathBuf,
    /// The pack read whole.
    pub pack: PackText,
    /// The human's character; none at an all-AI table.
    pub human: Option<Handle>,
    /// The human's character's card, for the suggester (AGT-181); empty for one with none.
    pub human_card: String,
    /// The AI players, in the pack's order, each with its card and class.
    pub ai: Vec<(Handle, String, String)>,
    /// What the table calls each party member: its handle, its card's name, the pack's names.
    pub names: HashMap<Handle, Vec<String>>,
    /// The prompts.
    pub prompts: Prompts,
    /// The living world's campaign (AGT-80), when the pack has a `campaign.json`: the run goes
    /// wherever the road takes it, from its start place, and ends on the campaign's terms.
    pub campaign: Option<CampaignPack>,
    /// Each scene's place pictures, the world's party map and its chapter drawings, for the
    /// human's seat; empty at an all-AI table, as nobody looks.
    pub art: CastArt,
    /// The seat a made hero takes (CON-92), sent with the scene loads; empty without one, and
    /// in a pack seated by role, where the hero joins by [`Cast::seating`].
    pub seats: Vec<nat20_api_contract::CastSeat>,
    /// The seat a made hero sits in (CON-92), whoever plays the hero: the person at the phone,
    /// or an AI player at an all-AI table. None without a made hero.
    pub hero_seat: Option<Handle>,
    /// How a pack seated by role seats its company for this hero (rule S3 of
    /// `docs/design/prologue-party-and-handoff-design.md`); none for any other pack.
    pub seating: Option<crate::pack::company::Seating>,
    /// The Narrator's line of the route in such a pack (rule S9): who left, who the hero is and
    /// of what trade, who the headers' roles are.
    pub route_line: Option<String>,
    /// The Narrator's line of the saved party's dead, whose seats are empty (API-122).
    pub fallen_line: Option<String>,
}

/// What the human's seat draws of the pack's world (TS `driver.ts` with a web seat).
#[derive(Default)]
pub struct CastArt {
    /// Each scene's place record and its pictures in English, by scene id (AGT-159);
    /// [`Cast::pictures_in`] gives a run's language.
    pub pictures: indexmap::IndexMap<String, crate::pack::pick::ScenePictures>,
    /// The world's baked party map (MAP-40).
    pub map: Option<crate::seat_map::MapSource>,
    /// The world's chapter drawings (MAP-52).
    pub chapter: Option<crate::pack::chapter::ChapterBook>,
}

impl Cast {
    /// The adventure's title.
    pub fn title(&self) -> String {
        self.pack.adventure.title.clone()
    }

    /// The adventure's title in `language`: a Russian run's is the pack's `title_ru`, when it
    /// has one.
    pub fn title_in(&self, language: Language) -> String {
        let adventure = &self.pack.adventure;
        match language {
            Language::Ru => adventure
                .title_ru
                .clone()
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| adventure.title.clone()),
            Language::En => adventure.title.clone(),
        }
    }

    /// Each scene's place and its pictures in `language`: a Russian run's have their Russian names
    /// and words (MAP-39). Empty when no human is seated.
    pub fn pictures_in(
        &self,
        language: Language,
    ) -> Result<IndexMap<String, crate::pack::pick::ScenePictures>, String> {
        if language == Language::En || self.art.pictures.is_empty() {
            return Ok(self.art.pictures.clone());
        }
        crate::pack::pick::read_scene_pictures(&self.dir, &self.pack.adventure, true)
    }

    /// The title of the adventure that comes after this one, when its skeleton names one
    /// (`then`, prologue party design H3): the pack in the folder beside this pack's.
    pub fn then_title_in(&self, language: Language) -> Option<String> {
        let then = self.pack.adventure.then.as_ref()?;
        let next = crate::pack::read::read_skeleton(&self.dir.parent()?.join(then)).ok()?;
        let ru = next
            .title_ru
            .filter(|t| language == Language::Ru && !t.is_empty());
        Some(ru.unwrap_or(next.title))
    }

    /// The made hero an AI player plays, as (name, seat handle): the one the Narrator takes the
    /// adventure's "the human" to mean. None with a person at the table, or with no made hero.
    pub fn heros_story(&self) -> Option<(String, String)> {
        let seat = self.hero_seat.as_ref().filter(|_| self.human.is_none())?;
        let names = self.names.get(seat);
        let name = names.and_then(|n| n.first()).unwrap_or(&seat.0);
        Some((name.clone(), seat.0.clone()))
    }

    /// The seats whose character is not the handle's own, each with the character's name: a made
    /// hero's, whoever plays them. The other players hear such a seat by this name (AGT-227).
    pub fn called(&self) -> HashMap<Handle, String> {
        let hero = self.hero_seat.as_ref().and_then(|seat| {
            // The name on the hero's card, as [`Cast::seat_names`] reads it.
            let name = self.names.get(seat)?.get(1)?;
            (!name.eq_ignore_ascii_case(&seat.0)).then(|| (seat.clone(), name.clone()))
        });
        hero.into_iter().collect()
    }

    /// How the seat names each party member: the name on its card.
    pub fn seat_names(&self) -> BTreeMap<String, String> {
        self.names
            .iter()
            .map(|(h, names)| (h.0.clone(), names.get(1).unwrap_or(&h.0).clone()))
            .collect()
    }

    /// The AI players' seats that `seated` does not have: a story's save names every seat that
    /// plays in it, so these were empty when it began, their characters dead in its saved
    /// party (API-122).
    pub fn empty_in(&self, seated: &BTreeMap<String, Value>) -> Vec<String> {
        let ai = self.ai.iter().map(|(handle, _, _)| &handle.0);
        ai.filter(|h| !seated.contains_key(*h)).cloned().collect()
    }

    /// How the seat names each party member in `language`: a Russian run's is the member's
    /// `name_ru`, when the pack gives one (a made hero has none, and keeps the name on its card).
    pub fn seat_names_in(&self, language: Language) -> BTreeMap<String, String> {
        let mut names = self.seat_names();
        if language == Language::Ru {
            for p in &self.pack.adventure.party {
                let ru = p.name_ru.as_ref().filter(|r| !r.is_empty());
                if let (Some(ru), Some(name)) = (ru, names.get_mut(&p.handle)) {
                    ru.clone_into(name);
                }
            }
        }
        names
    }

    /// The Russian names an AI player's prompt gives (AGT-38): the party's, then the places the
    /// party knows; never an NPC's (Rule 3). Empty in English.
    pub fn player_names(&self, language: Language) -> Result<Vec<String>, String> {
        if language == Language::En {
            return Ok(Vec::new());
        }
        let mut names = crate::agents::language::russian_names(&self.pack.adventure, false);
        names.extend(crate::pack::campaign::known_place_names(&self.dir)?);
        Ok(names)
    }

    /// What a Russian seat calls the pack's and the world's things (TS `seatRuNames`, AGT-98):
    /// the world's places, goods, peoples and place NPCs, the party as [`Cast::seat_names_in`]
    /// names it, each NPC
    /// (`npc:<id>` and its bare id) by the glossary's word for it or the name part of its
    /// `name_ru`, and each anchor (`anchor:<id>`). Empty in English.
    pub fn seat_ru_names(&self, language: Language) -> Result<IndexMap<String, String>, String> {
        if language == Language::En {
            return Ok(IndexMap::new());
        }
        let adventure = &self.pack.adventure;
        let mut names = crate::pack::campaign::world_seat_names(&self.dir)?;
        // Every seat, a made hero's with no Russian name by the name on its card: the seat
        // names a handle it has no Russian word for by the handle itself.
        names.extend(self.seat_names_in(language));
        for n in &adventure.npcs {
            let short = adventure.glossary_ru.get(&crate::words::titled(&n.id));
            let name = short.cloned().or_else(|| {
                n.name_ru
                    .as_deref()
                    .filter(|r| !r.is_empty())
                    .map(crate::pack::campaign::short_ru)
            });
            if let Some(name) = name {
                names.insert(format!("npc:{}", n.id), name.clone());
                names.insert(n.id.clone(), name);
            }
        }
        for (id, name) in &adventure.anchors_ru {
            names.insert(format!("anchor:{id}"), name.clone());
        }
        Ok(names)
    }
}

/// Reads `scenarios/<adventure>` of the writers' content ([`crate::pack::studio`]) and casts its
/// party (TS `castParty`): the human on the pack's human seat when `seated`, every other member an
/// AI player with its card and its class from its pregen in the first scene. `repo` gives the
/// prompts.
pub fn cast(repo: &Path, adventure: &str, seated: bool) -> Result<Cast, String> {
    cast_seated(repo, adventure, seated, None)
}

/// Who plays a made hero (CON-92): the person at the phone, or an AI player at a table where
/// every character is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeroAt {
    /// The human's seat, a phone's.
    Phone,
    /// An AI player's seat: the hero's card is the book's entry, and the table calls on that
    /// player by the hero's own name.
    AiSeat,
}

/// [`cast`] with the made hero `hero` (CON-92, own-hero design §6.2) at the human's seat: the
/// hero, a character saved in the characters folder, takes the seat of the companion who shares
/// their trade, built from the hero's own build at every scene load; the table reads the hero's
/// name and look for that seat. The rest is the world's default table.
pub fn cast_hero(repo: &Path, adventure: &str, hero: &str) -> Result<Cast, String> {
    cast_hero_without(repo, adventure, (hero, HeroAt::Phone), NOBODY_DEAD)
}

/// [`cast_hero`] with whoever plays the hero, for a hero whose saved party holds `dead` of the
/// table's seats dead (API-122, CON-155): nobody sits there. Refused, in the run's language,
/// when the hero's own seat is among them.
pub fn cast_hero_without(
    repo: &Path,
    adventure: &str,
    (hero, at): (&str, HeroAt),
    dead: (&[String], Language),
) -> Result<Cast, String> {
    let character = characters::read_made(hero)
        .map_err(|_| format!("There is no hero {hero} in the characters folder."))?;
    let build: Value = read_json(&nat20_api_server::paths::find_build(hero)?)?;
    let class = build["class"].as_str().unwrap_or_default();
    let trade = class.rsplit('.').next().unwrap_or(class);
    let seats = crate::made_hero::cast(trade, hero).ok_or_else(|| {
        format!(
            "{} is a {trade}: no companion's seat fits that trade.",
            character.header.name
        )
    })?;
    let seat = seats[0].handle.0.clone();
    let name = &character.header.name;
    if at == HeroAt::AiSeat && dead.0.contains(&seat) {
        return Err(crate::words::Seat(dead.1).your_character_is_dead(name));
    }
    let taken = HeroSeat {
        seat: &seat,
        id: hero,
        at,
    };
    let mut cast = cast_with(
        repo,
        adventure,
        at == HeroAt::Phone,
        None,
        Some(taken),
        dead,
    )?;
    // An AI player is called on by every name the table has for its seat, and in a pack seated
    // by role the seat's handle is the name of the one who left: the hero's player answers to
    // the hero's own name alone.
    let mut names = match at {
        HeroAt::Phone => vec![seat.clone(), name.clone()],
        // The second name is the one the seat shows ([`Cast::seat_names`]).
        HeroAt::AiSeat => vec![name.clone(), name.clone()],
    };
    for n in &character.header.names {
        if !names.contains(n) {
            names.push(n.clone());
        }
    }
    cast.names.insert(Handle(seat.clone()), names);
    if at == HeroAt::AiSeat {
        let player = cast.ai.iter_mut().find(|(handle, _, _)| handle.0 == seat);
        let player = player.ok_or_else(|| format!("{adventure}: the table has no seat {seat}"))?;
        (player.1, player.2) = (hero_card(&character), trade.to_owned());
    }
    cast.hero_seat = Some(Handle(seat));
    // In a pack seated by role no scene file places the hero's seat: the table joins the hero
    // and each companion as the scenes' headers say (rules S3 and S4).
    let characters = characters::characters_dir();
    let (adventure, scenes) = (&cast.pack.adventure, &cast.pack.text_scenes);
    cast.seating = crate::pack::company::Seating::of(adventure, scenes, trade, hero, &characters)?;
    match &cast.seating {
        None => cast.seats = seats,
        Some(seating) => {
            cast.route_line = Some(seating.route_line_in(name, &characters));
        }
    }
    Ok(cast)
}

/// The card of a made hero's AI player (CON-92): the card below the header when the hero's
/// `character.md` has one, else the book's entry, which is all a made hero's file holds: the
/// name, how the hero is spoken of, the description the clerk wrote, and the oath.
fn hero_card(character: &characters::Character) -> String {
    let card = crate::pack::company::without_route_notes(&character.card);
    if !card.trim().is_empty() {
        return card;
    }
    let header = &character.header;
    let mut card = format!("# {}\n", header.name);
    if let Some(pronouns) = header.pronouns.as_deref().filter(|p| !p.is_empty()) {
        card.push_str(&format!("\nSpoken of as {pronouns}.\n"));
    }
    if let Some(look) = header.look.as_deref().filter(|l| !l.is_empty()) {
        card.push_str(&format!("\n## In the arrivals book\n\n{look}\n"));
    }
    if let Some(oath) = header.oath.as_deref().filter(|o| !o.is_empty()) {
        card.push_str(&format!("\n## The oath\n\n{oath}\n"));
    }
    card
}

/// A made hero's seat at the table: the seat, the hero's id and who plays them.
#[derive(Clone, Copy)]
struct HeroSeat<'a> {
    seat: &'a str,
    id: &'a str,
    at: HeroAt,
}

/// [`cast`], seating `table` instead of the world's default (MAP-47, characters design §6.3):
/// who sits, in seat order, and whose seat is the human's. Each character once, each one the
/// first scene stands, and every one it stands: a first scene that seats whoever the table names
/// comes with the editor (§7 q8).
pub fn cast_seated(
    repo: &Path,
    adventure: &str,
    seated: bool,
    table: Option<&TableSeats>,
) -> Result<Cast, String> {
    cast_with(repo, adventure, seated, table, None, NOBODY_DEAD)
}

/// Nobody of the table is dead: the cast is whole, and nothing is refused in any language.
const NOBODY_DEAD: (&[String], Language) = (&[], Language::En);

/// [`cast_seated`] for a saved party that holds `dead` of the table's seats dead (API-122): the
/// engine builds none of them again, so the table seats nobody there, neither a player nor a
/// name. Refused, in the run's `language`, when the human's own seat is among them.
pub fn cast_without(
    repo: &Path,
    adventure: &str,
    seated: bool,
    table: Option<&TableSeats>,
    dead: (&[String], Language),
) -> Result<Cast, String> {
    cast_with(repo, adventure, seated, table, None, dead)
}

/// `table` with the seats of `dead` empty; the world's table when none was named.
fn without_the_dead(
    dir: &Path,
    adventure: &str,
    seated: bool,
    table: Option<characters::Table>,
    (dead, language): (&[String], Language),
) -> Result<Option<characters::Table>, String> {
    if dead.is_empty() {
        return Ok(table);
    }
    let table = match table {
        Some(table) => Some(table),
        None => characters::world_table(dir)?,
    };
    let Some(mut table) = table else {
        return Err(format!(
            "{adventure} has no world table, so a party with its dead has no seats in it."
        ));
    };
    if let Some(human) = table.human.as_ref().filter(|h| seated && dead.contains(h)) {
        let read = characters::read_character(human);
        let name = read.map_or_else(|_| human.clone(), |c| c.header.name);
        return Err(crate::words::Seat(language).your_character_is_dead(&name));
    }
    table.party.retain(|seat| !dead.contains(seat));
    Ok(Some(table))
}

/// What the Narrator is told of the saved party's `dead`: the world's lore names the whole
/// company, and nobody sits in their seats.
fn fallen_line(dead: &[String]) -> Option<String> {
    let name = |seat: &String| {
        let read = characters::read_character(seat);
        read.map_or_else(|_| seat.clone(), |c| c.header.name)
    };
    let names: Vec<String> = dead.iter().map(name).collect();
    let (last, rest) = names.split_last()?;
    let (who, are) = match rest {
        [] => (last.clone(), "is"),
        rest => (format!("{} and {last}", rest.join(", ")), "are"),
    };
    Some(format!(
        "{who} died before this story began and {are} not in the party. Nobody plays the dead: \
         they neither speak nor act, and the living may speak of them."
    ))
}

/// The cast, with the made hero's seat when `hero` is given, and the seats of `dead` empty.
fn cast_with(
    repo: &Path,
    adventure: &str,
    seated: bool,
    table: Option<&TableSeats>,
    hero: Option<HeroSeat>,
    dead: (&[String], Language),
) -> Result<Cast, String> {
    let dir = adventure_dir(adventure)?;
    let table = table_of(&dir, adventure, table, hero)?;
    let table = without_the_dead(&dir, adventure, seated, table, dead)?;
    let fallen_line = fallen_line(dead.0);
    let pack = read_pack_seated(&dir, table.as_ref())?;
    // Who stands in a pack seated by role turns on the hero's trade (rule S3 of
    // `docs/design/prologue-party-and-handoff-design.md`).
    if hero.is_none() && crate::pack::company::seated_by_role(&pack.text_scenes) {
        return Err(format!(
            "{adventure} seats its company by the hero's trade, so it starts only with a made hero."
        ));
    }
    let campaign = read_campaign(&dir)?;
    let adv = &pack.adventure;
    let human = if seated {
        let h = adv
            .party
            .iter()
            .find(|p| p.seat == SeatKind::Human)
            .ok_or_else(|| format!("{adventure}: the party has no human seat"))?;
        Some(Handle(h.handle.clone()))
    } else {
        None
    };
    // A table with a made hero holds each companion's notes for the route the hero's seat
    // makes: both in a pack seated by role, the prologue, and only *after* anywhere else (S7).
    let seated_by_role = crate::pack::company::seated_by_role(&pack.text_scenes);
    let route = hero.map(|hero| (hero.seat, seated_by_role));
    let (names, ai, human_card) = party_of(&dir, adventure, &pack, human.as_ref(), route)?;
    let prompts = Prompts::from_files(&repo.join("prompts"))?;
    let art = if seated {
        CastArt {
            pictures: crate::pack::pick::read_scene_pictures(&dir, adv, false)?,
            map: crate::seat_map::pack_map(&dir, adv)?,
            chapter: crate::pack::chapter::pack_chapter(&dir, adv)?,
        }
    } else {
        CastArt::default()
    };
    Ok(Cast {
        repo: repo.to_path_buf(),
        dir,
        pack,
        human,
        human_card,
        ai,
        names,
        prompts,
        campaign,
        art,
        seats: Vec::new(),
        hero_seat: None,
        seating: None,
        route_line: None,
        fallen_line,
    })
}

/// The adventure's folder in the writers' checkout.
fn adventure_dir(adventure: &str) -> Result<PathBuf, String> {
    if adventure.is_empty()
        || !adventure
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err(format!(
            "{adventure:?} is not an adventure's name: lowercase letters, digits, `_` and `-`."
        ));
    }
    // The message is on the /admin wire (contract/seat/adventure.jsonl): no path of this machine.
    let studio = crate::pack::studio();
    if !studio.is_dir() {
        return Err(
            "The server has no writers' content: run `cargo run -p xtask -- studio` \
             in its checkout, or set $NAT20_STUDIO."
                .to_string(),
        );
    }
    let dir = studio.join("scenarios").join(adventure);
    if !dir.is_dir() {
        return Err(format!(
            "No adventure {adventure} in the server's checkout (`scenarios/`)."
        ));
    }
    Ok(dir)
}

/// The table's seats when they are not the pack's own: the ones `table` names, or the world's with
/// `hero` in the seat they take.
fn table_of(
    dir: &Path,
    adventure: &str,
    table: Option<&TableSeats>,
    hero: Option<HeroSeat>,
) -> Result<Option<characters::Table>, String> {
    let table = table.map(named_table).transpose()?;
    if let Some(table) = &table {
        stands_the_table(dir, table)?;
    }
    let Some(HeroSeat { seat, id, at }) = hero else {
        return Ok(table);
    };
    let mut world = characters::world_table(dir)?.ok_or_else(|| {
        format!("{adventure} has no world table, so a made hero has no seat in it yet.")
    })?;
    if !world.party.iter().any(|p| p == seat) {
        return Err(format!(
            "{adventure}'s table has no {seat}, the seat a hero of this trade takes."
        ));
    }
    // At an all-AI table the hero's seat is an AI player's, as every other is.
    world.human = (at == HeroAt::Phone).then(|| seat.to_owned());
    world.stands_in.insert(seat.to_owned(), id.to_owned());
    Ok(Some(world))
}

/// What the table calls each party member, by handle.
type PartyNames = HashMap<Handle, Vec<String>>;

/// The AI players, each with its card and class.
type AiPlayers = Vec<(Handle, String, String)>;

/// What the table calls each of the party, the AI players among them with card and class, and the
/// human's character's card. `route`: who left for the made hero, and whether this is the
/// prologue (rule S7).
fn party_of(
    dir: &Path,
    adventure: &str,
    pack: &PackText,
    human: Option<&Handle>,
    route: Option<(&str, bool)>,
) -> Result<(PartyNames, AiPlayers, String), String> {
    let adv = &pack.adventure;
    let card_of = |card: &Option<String>| -> Result<String, String> {
        let Some(c) = card else {
            return Ok(String::new());
        };
        let text = std::fs::read_to_string(dir.join(c)).map_err(|e| format!("{c}: {e}"))?;
        let Some((left, prologue)) = route else {
            return Ok(characters::card_of(&text));
        };
        let whole = characters::card_of_whole(&text);
        crate::pack::company::card_on_route(&whole, left, prologue).map_err(|e| format!("{c}: {e}"))
    };
    let classes = classes(dir, pack)?;
    let mut ai = Vec::new();
    let mut names = HashMap::new();
    let mut human_card = String::new();
    for p in &adv.party {
        let card = card_of(&p.card)?;
        let mut all = vec![p.handle.clone()];
        for n in
            std::iter::once(card_name(&p.handle, &card)).chain(p.names.clone().unwrap_or_default())
        {
            if !all.contains(&n) {
                all.push(n);
            }
        }
        names.insert(Handle(p.handle.clone()), all);
        if human.is_some_and(|h| h.0 == p.handle) {
            human_card = card;
            continue;
        }
        if p.card.is_none() {
            return Err(format!(
                "{adventure}: party {} has an AI seat and no card",
                p.handle
            ));
        }
        let class = classes.get(&p.handle).cloned().ok_or_else(|| {
            format!("{adventure}: party {} has an AI seat and no pregen in the first scene, so no class", p.handle)
        })?;
        ai.push((Handle(p.handle.clone()), card, class));
    }
    Ok((names, ai, human_card))
}

/// The play command's table, checked before any file of it is read: each id a character's
/// folder name, each once, the human one of them.
fn named_table(seats: &TableSeats) -> Result<characters::Table, String> {
    if seats.party.is_empty() {
        return Err("The table names nobody: name who sits, in seat order.".into());
    }
    let mut seen = HashSet::new();
    for id in &seats.party {
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return Err(format!(
                "{id:?} is not a character's name: lowercase letters, digits, `_` and `-`."
            ));
        }
        if !seen.insert(id.as_str()) {
            return Err(format!("The table seats {id} twice."));
        }
    }
    if let Some(human) = &seats.human
        && !seats.party.contains(human)
    {
        return Err(format!(
            "The human's seat is {human}'s, and {human} is not at the table."
        ));
    }
    Ok(characters::Table {
        party: seats.party.clone(),
        human: seats.human.clone(),
        stands_in: BTreeMap::new(),
    })
}

/// The first scene stands each character the table names, built from that character's own
/// build, and stands nobody of the party the table leaves out.
fn stands_the_table(dir: &Path, table: &characters::Table) -> Result<(), String> {
    // A scene entry is its id alone (a text scene) or a record with its id.
    let entry = read_json::<Value>(&skeleton_file(dir))?["scenes"][0].clone();
    let first = entry
        .as_str()
        .or_else(|| entry["id"].as_str())
        .ok_or("the adventure has no scene")?;
    let scene: Value = read_json(&dir.join("scenes").join(format!("{first}.json")))?;
    let creatures: Vec<&Value> = scene["creatures"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    for id in &table.party {
        let character = characters::read_character(id)
            .map_err(|_| format!("There is no character {id} in `characters/`."))?;
        let build = character.build.map(|(build, _)| build);
        let pregen = creatures
            .iter()
            .find(|c| c["handle"] == json!(id))
            .and_then(|c| c["pregen"].as_str());
        if pregen.is_none() || pregen != build.as_deref() {
            return Err(format!(
                "{} doesn't stand in this adventure's first scene, so this table can't seat them yet.",
                character.header.name
            ));
        }
    }
    for c in creatures {
        if let Some(handle) = c["handle"].as_str()
            && c["pregen"].is_string()
            && !table.party.iter().any(|id| id == handle)
        {
            return Err(format!(
                "This adventure's first scene stands {handle}, and the table leaves {handle} out: name every one it stands."
            ));
        }
    }
    Ok(())
}

/// Each party member's class from its pregen in the pack's first scene (`nat20_core::class.fighter`
/// is `fighter`); in a pack seated by role, whose scene files place no party, from the
/// companion's own build.
fn classes(dir: &Path, pack: &PackText) -> Result<HashMap<String, String>, String> {
    let adv = &pack.adventure;
    let seated_by_role = crate::pack::company::seated_by_role(&pack.text_scenes);
    let Some(first) = adv.scenes.first() else {
        return Err("the adventure has no scene".into());
    };
    let file = dir.join("scenes").join(format!("{}.json", first.id));
    let scene: Value = read_json(&file)?;
    let mut out = HashMap::new();
    for p in &adv.party {
        let pregen = scene["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["handle"] == json!(p.handle))
            .and_then(|c| c["pregen"].as_str());
        let Some(pregen) = pregen else {
            // A pack seated by role places no party in a file (rule S4 of
            // `docs/design/prologue-party-and-handoff-design.md`): a companion's class is their
            // own build's (rule S5).
            let characters = crate::pack::characters::characters_dir();
            if seated_by_role
                && let Ok((_, class)) =
                    crate::pack::company::companion_build(&characters, &p.handle)
            {
                out.insert(p.handle.clone(), class);
            }
            continue;
        };
        // Where the engine reads it, so the cast and the sheets agree.
        let sheet: Value = read_json(&nat20_api_server::paths::find_build(pregen)?)?;
        if let Some(class) = sheet["class"].as_str() {
            out.insert(
                p.handle.clone(),
                class.rsplit('.').next().unwrap_or(class).to_string(),
            );
        }
    }
    Ok(out)
}

/// Checks that the engine starts a session from `party`'s saved roster on `cast`'s pack, as the
/// game's own start will (`bad_roster` for a pregen this build lacks, a handle twice, a contract
/// under way at a site): a refusal before the table opens, not a dead table after. Gives the
/// seats the engine leaves empty: the party's dead, whom no scene builds again (API-122). A
/// caravan on the road carries its dead, so their seats are not empty; only the engine knows
/// which it is, so the first scene is loaded to see.
pub async fn check_party(cast: &Cast, party: &Party) -> Result<Vec<String>, String> {
    let Some(loaded) = &party.loaded else {
        return Ok(Vec::new());
    };
    let named = |why: String| format!("{}: {why}", party.name);
    let site = site_of(&cast.pack.adventure)?;
    let (dir, roster) = (&cast.dir, Some(&loaded.roster));
    let engine = GameEngine::start_with_roster("party-check", dir, Some(1), site, roster, None);
    let engine = engine.await.map_err(named)?;
    let dead = party.dead();
    if dead.is_empty() {
        return Ok(dead);
    }
    let load = Command::LoadScene {
        scene_id: first_scene(cast)?.to_string(),
        party: Vec::new(),
        cast: cast.seats.clone(),
        join: Vec::new(),
        released: Vec::new(),
    };
    let loaded = engine.request("dm", load).await.map_err(named)?;
    let Some(CommandResult::LoadScene {
        state: State::Dm { creatures, .. },
        ..
    }) = loaded.result
    else {
        let why = loaded.error.map_or_else(String::new, |e| e.message);
        return Err(named(format!("its first scene does not load: {why}")));
    };
    let here = |seat: &String| creatures.iter().any(|c| c.handle.0 == *seat);
    Ok(dead.into_iter().filter(|seat| !here(seat)).collect())
}

/// Checks that this build stands `cast`'s table at the start of the scene `save` is of, as the
/// game's own start will: a refusal before the table opens, and the story is safe.
pub async fn check_again(cast: &Cast, save: &SceneSave) -> Result<(), String> {
    let options = LiveOptions {
        again: Some(Box::new(save.clone())),
        ..LiveOptions::for_seat(true)
    };
    let site = site_of(&cast.pack.adventure)?;
    let engine = GameEngine::start_again("check", &cast.dir, Some(1), site, save, None).await?;
    let engine = Arc::new(engine);
    let (game, _emits) = GameState::new(table_options(cast, &engine, false, options.language)?);
    // Nobody is woken: the scripted agents only fill the seats.
    let player = |(h, _, _): &(Handle, _, _)| {
        Arc::new(ScriptedPlayer::new(&h.0, ScriptedPlayerPolicy::default())) as _
    };
    let players = cast.ai.iter().map(player).collect();
    let lo = LoopOptions::new(game, Arc::new(RoadDm), players, None);
    let table = TableLoop::new(loop_options(cast, &options, lo)?);
    let begun = table.begin(first_scene(cast)?, None).await;
    begun.map_err(|e| e.message().to_owned())
}

/// Aborts a task when dropped: on every way out of `play`, a panic's too.
struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// The seat's people book from the pack (TS `peopleBook`, AGT-107): the party's forms and looks,
/// and the pack's own people who have names, so the People page lists the companions and whoever
/// a scene places. No Russian lines: the live game plays English.
fn people_book(cast: &Cast, language: Language) -> Result<PeopleBook, String> {
    let adventure = &cast.pack.adventure;
    let records = crate::pack::read::world_people(&cast.dir, adventure)?;
    let look = |n: &Npc| {
        let record = records.get(n.person.as_ref()?)?;
        let ru = record.look_ru.clone().filter(|_| language == Language::Ru);
        ru.or_else(|| record.look.clone())
    };
    let places = cast.pictures_in(language)?;
    Ok(PeopleBook {
        lines: HashMap::new(),
        party: adventure
            .party
            .iter()
            .map(|p| PartyPerson {
                handle: p.handle.clone(),
                names: p.names.clone().unwrap_or_default(),
                look: p.look.clone(),
                look_ru: p.look_ru.clone(),
                pronouns: p.pronouns.clone(),
            })
            .collect(),
        npcs: adventure
            .npcs
            .iter()
            .filter_map(|n| {
                let names = n.names.clone().filter(|names| !names.is_empty())?;
                Some(PackPerson {
                    id: n.id.clone(),
                    names,
                    look: look(n),
                    stands: stands_of(adventure, n),
                    made_up: false,
                })
            })
            .collect(),
        places: places.into_iter().map(|(id, p)| (id, p.name)).collect(),
        own: own_creatures(&cast.dir, adventure)?,
    })
}

/// The handles each scene's file gives its creatures and its spawns (AGT-217).
fn own_creatures(
    dir: &Path,
    adventure: &Adventure,
) -> Result<HashMap<String, Vec<String>>, String> {
    let of = |id: &String| {
        let file: Value = read_json(&dir.join("scenes").join(format!("{id}.json")))?;
        let list = |of: &Value| of["creatures"].as_array().cloned().unwrap_or_default();
        let spawns = file["spawns"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(list);
        let all = list(&file).into_iter().chain(spawns);
        let handles = all.filter_map(|c| c["handle"].as_str().map(str::to_owned));
        Ok((id.clone(), handles.collect()))
    };
    adventure.scenes.iter().map(|s| of(&s.id)).collect()
}

/// The scenes of the pack that have `npc`, as one present or as a creature (AGT-217).
fn stands_of(adventure: &Adventure, npc: &Npc) -> Vec<Stand> {
    let creatures = npc.creatures.as_deref().unwrap_or_default();
    let stand = |scene: &Scene| {
        let own = creatures.iter().filter(|c| c.scene == scene.id);
        let handles: Vec<String> = own.map(|c| c.handle.clone()).collect();
        (scene.npcs.contains(&npc.id) || !handles.is_empty()).then(|| Stand {
            scene: scene.id.clone(),
            handles,
        })
    };
    adventure.scenes.iter().filter_map(stand).collect()
}

/// The pack's site as `new_session.site` takes it (ENG-44).
pub(crate) fn site_of(adventure: &Adventure) -> Result<Option<Value>, String> {
    adventure
        .site
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|e| e.to_string())
}

/// Plays `cast` to its end with the run's files in `run_dir`, its model calls through `transport`
/// and the human at `seat` (none at an all-AI table). `stop` ends the run as an operator stop at
/// its next decision; the run folder is written either way.
pub async fn play(
    cast: Cast,
    options: LiveOptions,
    run_dir: &Path,
    agents: AgentWire,
    seat: Option<SeatHandle>,
    stop: CancellationToken,
) -> Result<RunReport, Failed> {
    std::fs::create_dir_all(run_dir).map_err(|e| format!("{}: {e}", run_dir.display()))?;
    // The run's language reaches the agents through their prompts (CON-82); the seat's words
    // and names follow it.
    let language = options.language;
    let adventure = &cast.pack.adventure;
    // The pack's site keeps its deeds (ENG-44): a person killed in one scene stays dead later.
    let site = site_of(adventure)?;
    let party = options.party.as_ref();
    let (engine, engine_log) = start_engine(&cast, &options, run_dir, site).await?;
    create_tapes(run_dir)?;
    let mut record = run_record(&cast, &options, run_dir, engine.seed)?;
    record.roster = party.map(Party::record);
    let (game, emits) = GameState::new(table_options(&cast, &engine, seat.is_some(), language)?);
    let night_save = NightSave::default();
    if let Some(party) = party.filter(|_| options.reopen.is_none() && options.again.is_none()) {
        game.with(|s| s.log(RecordKind::System, &party.line(), "table", About::default()));
    }
    let asking = seat.clone();
    if let Some(seat) = &seat {
        agents.follow_minds(seat.minds());
    }
    let choices_log = seat.as_ref().map(|seat| log_choices(seat, game.clone()));
    // An early return or a panic ends the observer too: left running it holds the game and the
    // transcript's senders, and the writer would wait on it for good.
    let _choices_guard = choices_log
        .as_ref()
        .map(|observer| AbortOnDrop(observer.abort_handle()));
    let seat: Option<Arc<dyn Seat>> = seat.map(|s| Arc::new(s) as Arc<dyn Seat>);
    let writer = tokio::spawn(write_out(
        emits,
        Some(run_dir.join("transcript.jsonl")),
        Some(run_dir.join("inputs.jsonl")),
        seat.clone(),
    ));
    follow_the_run(&agents, &engine, run_dir)?;
    let bestiary = bestiary(&engine).await?;
    let minds = (asking.as_ref(), bestiary.as_slice());
    let at = seat_the_agents(&cast, &options, &agents, minds, (run_dir, &game))?;
    let mut lo = loop_options(
        &cast,
        &options,
        LoopOptions::new(game.clone(), Arc::new(at.dm), at.players, seat),
    )?;
    lo.run_dir = Some(run_dir.to_path_buf());
    lo.bestiary = bestiary;
    let handed = Handed::default();
    lo.then = next_of(&cast, &options, &engine, &record.run_id, &handed);
    // Nobody leaves an all-AI game to come back to it.
    lo.saves = asking.is_some();
    lo.suggester = at.suggester;
    if let Some(campaign) = &mut lo.campaign {
        // The party is saved after every night too, so a crash loses at most one day (API-45).
        campaign.on_night = party
            .cloned()
            .map(|party| save_each_night(party, &engine, &game, &record.run_id, &night_save));
    }
    let table = TableLoop::new(lo);
    if let Some(save) = &options.reopen {
        reopen(&table, save, run_dir).map_err(Failed::outdated)?;
    }
    // The writer ends once the last handle on the game's state goes, when the table is dropped.
    drop(game);
    let first = first_scene(&cast)?;
    // Written once the table is set: an error before it leaves no record of a run that never began.
    record.write(run_dir)?;
    let watcher = Watcher::start(&table, &options, asking, agents, stop);
    let report = table.run(first, None).await;
    watcher.end(run_dir).await;
    if let (Some(party), Some(roster)) = (party, &mut record.roster) {
        let hand = handed.lock().unwrap_or_else(PoisonError::into_inner).take();
        let run = (record.run_id.as_str(), table.started());
        save_at_exit(hand, run, party, &engine, roster, &night_save).await;
    }
    drop(table);
    // The choices' observer holds the game, and with it the transcript's senders: it ends here, or
    // the writer below would wait on it for a table that is over.
    if let Some(observer) = choices_log {
        observer.abort();
        let _ = observer.await;
    }
    let written = tokio::time::timeout(Duration::from_secs(10), writer)
        .await
        .map_err(|_| "the writer did not end after the run".to_string())
        .and_then(|joined| joined.map_err(|e| e.to_string()))
        .and_then(|written| written);
    record.ended_at = Some(nat20_runtime::now_iso());
    record_end(&mut record, &report, adventure);
    // The report first, then run.json whatever came of it: a write that fails loses nothing the
    // run played, and run.json always says how it ended.
    let reported = write_report(run_dir, &report);
    // A broken engine log, a transcript writer that failed, or a report that could not be
    // written crashes the run once it ends: Dina's digest can't replay it, TS stops at the first
    // failed log write, and a reader of run.json must not count it as played through.
    let failed = engine_log.failed();
    for broke in failed
        .iter()
        .chain(written.as_ref().err())
        .chain(reported.as_ref().err())
    {
        record_broken(&mut record, broke);
    }
    let recorded = record.write(run_dir);
    let report = report?;
    let writes = [written, failed.map_or(Ok(()), Err), reported, recorded];
    closed(report.then.as_deref(), writes)?;
    Ok(report)
}

/// Whether a run that played to its report closed whole: the first of its last writes that
/// failed fails the run, and names the adventure the seat was told follows (`then`), which now
/// does not.
fn closed(then: Option<&str>, writes: [Result<(), String>; 4]) -> Result<(), Failed> {
    let whole: Result<(), String> = writes.into_iter().collect();
    whole.map_err(|why| Failed {
        why,
        outdated: false,
        then: then.map(str::to_string),
    })
}

/// Whether a level the made hero is owed is asked before the first scene opens (rule H5). The
/// game plays the hero's `own` party, and the story is new, or starts again from the start of
/// the adventure's `first` scene: that start was kept before the level was asked, so the level
/// is still owed there. A story that goes on from its `exact` save, or starts again at a later
/// scene (`again`), is past it, and there the level is the player's to take when they choose.
fn level_first(own: bool, exact: bool, again: Option<&str>, first: Option<&str>) -> bool {
    own && !exact && again.is_none_or(|scene| Some(scene) == first)
}

/// The run's engine and its log: a new session, one that goes on with a scene's save, or the one a
/// save stands on, asked again.
pub(crate) async fn start_engine(
    cast: &Cast,
    options: &LiveOptions,
    run_dir: &Path,
    site: Option<Value>,
) -> Result<(Arc<GameEngine>, EngineLogFile), Failed> {
    let dir = &cast.dir;
    if let Some(save) = &options.again {
        let file = EngineLogFile::create(run_dir)?;
        let (seed, log) = (options.seed, Some(file.log()));
        let engine = GameEngine::start_again("table", dir, seed, site, save, log).await?;
        return Ok((Arc::new(engine), file));
    }
    let Some(save) = &options.reopen else {
        let file = EngineLogFile::create(run_dir)?;
        let loaded = options.party.as_ref().and_then(|p| p.loaded.as_ref());
        let (roster, log) = (loaded.map(|l| &l.roster), Some(file.log()));
        let engine =
            GameEngine::start_with_roster("table", dir, options.seed, site, roster, log).await?;
        return Ok((Arc::new(engine), file));
    };
    let logged = save.halves(run_dir, ENGINE_LOG);
    let (logged, _) = logged.map_err(Failed::outdated)?;
    let file = EngineLogFile::go_on(run_dir)?;
    let (mark, log) = (save.engine.clone(), Some(file.log()));
    let engine = GameEngine::reopen("table", dir, logged, mark, log).await;
    let engine = engine.map_err(Failed::outdated)?;
    Ok((Arc::new(engine), file))
}

/// Puts the table where `save` left it, and then the record: a save this build can't take leaves
/// the folder as it was.
pub(crate) fn reopen(table: &TableLoop, save: &Save, run_dir: &Path) -> Result<(), String> {
    let (told, _) = save.halves(run_dir, "transcript.jsonl")?;
    let read = |line| serde_json::from_str(line).map_err(|e| format!("transcript.jsonl: {e}"));
    let lines = told.lines().map(read).collect::<Result<_, _>>()?;
    table.take_back(save.clone(), lines)?;
    // The struck beat's answers go into the save before the files they were in are cut: a process
    // that dies before its first beat loses none.
    let past = Past::read(run_dir, save)?;
    let lost = past.lost();
    let unplayed = past.unplayed();
    let save = Save {
        unplayed,
        ..save.clone()
    };
    save.write(run_dir)?;
    save.strike(run_dir)?;
    if lost {
        table.say_lost();
    }
    Ok(())
}

/// Both tapes exist from the start, empty until their first line: a folder without one is
/// incomplete, and the audit refuses it rather than read nothing as nothing said.
pub(crate) fn create_tapes(run_dir: &Path) -> Result<(), String> {
    for tape in ["transcript.jsonl", "inputs.jsonl"] {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(run_dir.join(tape))
            .map_err(|e| format!("could not write {tape}: {e}"))?;
    }
    Ok(())
}

/// Gives the agent wire this run's revision, the engine's log head, and its `usage.jsonl` for each
/// turn's tokens and times.
fn follow_the_run(
    agents: &AgentWire,
    engine: &Arc<GameEngine>,
    run_dir: &Path,
) -> Result<(), String> {
    // The wire outlives the run in the server's list, and the engine must not.
    let engine = Arc::downgrade(engine);
    agents.follow(move || engine.upgrade().map_or(0, |engine| engine.log_head()));
    let log = Mutex::new(UsageLog::new(Some(&run_dir.join("usage.jsonl")))?);
    agents.usage_to(Arc::new(move |record| {
        let added = log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .add(record);
        if let Err(why) = added {
            eprintln!("usage.jsonl: {why}");
        }
    }));
    Ok(())
}

/// The table's state as the run starts it: who sits, what they are called and the guards on what
/// is said.
pub(crate) fn table_options(
    cast: &Cast,
    engine: &Arc<GameEngine>,
    seated: bool,
    language: Language,
) -> Result<TableOptions, String> {
    let ai: Vec<Handle> = cast.ai.iter().map(|(h, _, _)| h.clone()).collect();
    let mut table = TableOptions::new(engine.clone(), cast.human.clone(), ai.clone());
    table.seated = seated;
    table.record_inputs = true;
    table.called = cast.called();
    table.names = Some(SeatNames::new(
        language,
        cast.seat_ru_names(language)?,
        people_book(cast, language)?,
    ));
    let ids = guards::pack_ids(&cast.dir)?;
    let rolls = engine.clone();
    table.speech_guard = Some(guards::speech_guard(
        ids.shown.clone(),
        Some(ids.dm_only.clone()),
    ));
    table.narration_guard = Some(guards::narration_guard(ids, move |id| {
        rolls
            .rolls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(id)
    }));
    Ok(table)
}

/// The run says which voice the window chose and how it asked the agents to think, and each
/// change, so a reader can tell whether the phone's choice reached the table (AGT-184, CON-142).
fn log_choices(seat: &SeatHandle, game: Arc<GameState>) -> JoinHandle<()> {
    let (mut voice, mut minds) = (seat.voice(), seat.minds());
    tokio::spawn(async move {
        loop {
            let line = tokio::select! {
                Ok(()) = voice.changed() => voice.borrow_and_update().map(voice_line),
                Ok(()) = minds.changed() => Some(minds_line(&minds.borrow_and_update())),
                else => break,
            };
            if let Some(line) = line {
                game.with(|s| s.log(RecordKind::System, &line, "table", About::default()));
            }
        }
    })
}

fn voice_line(voice: NarratorVoice) -> String {
    let name = crate::agents::dm::voice_name(voice);
    format!("The Narrator's voice: {name}.")
}

fn minds_line(minds: &Minds) -> String {
    let model = minds.narrator_model.as_deref();
    let effort = minds.players_effort.map(effort_name);
    let own = "the table's own";
    format!(
        "From the next scene on, the Narrator's model: {}; the AI players' effort: {}.",
        model.unwrap_or(own),
        effort.unwrap_or(own)
    )
}

/// The scene the game starts in: a campaign's start place, with the party fresh in it, or the
/// adventure's first scene.
pub(crate) fn first_scene(cast: &Cast) -> Result<&str, String> {
    match (&cast.campaign, cast.pack.adventure.scenes.first()) {
        (Some(campaign), _) => Ok(&campaign.start_scene),
        (None, Some(scene)) => Ok(&scene.id),
        (None, None) => Err("the adventure has no scene".into()),
    }
}

/// The creatures the Narrator may bring in beyond the pack's own (AGT-223), asked once.
async fn bestiary(engine: &GameEngine) -> Result<Vec<BestiaryEntry>, String> {
    let answer = engine.request("dm", Command::Bestiary {}).await?;
    match answer.result {
        Some(CommandResult::Bestiary { creatures }) => Ok(creatures),
        _ => Err(format!("no bestiary: {:?}", answer.error)),
    }
}

/// The table's agents at their places.
struct SeatedAgents {
    dm: ModelDm,
    players: Vec<Arc<dyn PlayerAgent>>,
    suggester: Option<Suggester>,
}

/// The table's agents at their places, with the prompt pack they are written from on the wire.
/// `run` is the run's folder and its game; `(seat, bestiary)`, the Narrator's window and the
/// creatures it may bring in.
fn seat_the_agents(
    cast: &Cast,
    options: &LiveOptions,
    agents: &AgentWire,
    seat: (Option<&SeatHandle>, &[BestiaryEntry]),
    run: (&Path, &GameState),
) -> Result<SeatedAgents, String> {
    let dm = narrator(cast, options, agents, seat)?;
    let players = player_agents(cast, options, agents)?;
    let suggester = suggester(cast, options, agents, run)?;
    let packed = std::iter::once(dm.pack_agent())
        .chain(players.iter().map(ModelPlayer::pack_agent))
        .chain(suggester.as_ref().map(Suggester::pack_agent))
        .collect();
    agents.carry(&cast.prompts.pack(packed))?;
    Ok(SeatedAgents {
        dm,
        players: players.into_iter().map(|p| Arc::new(p) as _).collect(),
        suggester,
    })
}

/// The AI players, in the cast's order.
fn player_agents(
    cast: &Cast,
    options: &LiveOptions,
    agents: &AgentWire,
) -> Result<Vec<ModelPlayer>, String> {
    let language = options.language;
    // The others' prompts name the human's character as the table calls it (CON-92: a made hero
    // in a companion's seat by the hero's name).
    let names = cast.seat_names();
    let human_name = cast
        .human
        .as_ref()
        .map(|h| names.get(&h.0).cloned().unwrap_or_else(|| h.0.clone()));
    let player_names = cast.player_names(language)?;
    let mut players = Vec::new();
    for (handle, card, class) in &cast.ai {
        let (model, effort) = &options.players;
        let mut config = ModelPlayerConfig::new(&handle.0, card, class, model, effort);
        config.human = human_name.clone().map_or(Human::None, Human::Named);
        config.wire = Some(agents.clone());
        // On a campaign the AI players get the road tools (AGT-80).
        config.living_world = cast.campaign.is_some();
        config.speech = Speech {
            language,
            names: player_names.clone(),
        };
        players.push(ModelPlayer::new(config, &cast.prompts)?);
    }
    Ok(players)
}

/// Who suggests moves to the human (AGT-181): nobody at a table with no human, or with the
/// suggestions off. Its instructions go into the run's inputs once, as every agent's: a question
/// is asked again with them.
fn suggester(
    cast: &Cast,
    options: &LiveOptions,
    agents: &AgentWire,
    (run_dir, game): (&Path, &GameState),
) -> Result<Option<Suggester>, String> {
    let (Some(hero), Some((model, effort))) = (&cast.human, &options.suggest) else {
        return Ok(None);
    };
    let suggester = Suggester::new(SuggesterConfig {
        hero: hero.clone(),
        card: cast.human_card.clone(),
        language: options.language,
        names: cast.player_names(options.language)?,
        model: model.clone(),
        effort: effort.clone(),
        prompt: cast.prompts.get(PromptName::Suggest).clone(),
        wire: agents.clone(),
        run_dir: Some(run_dir.to_path_buf()),
        limit: crate::suggest::LIMIT,
    })?;
    let seat = crate::suggest::seat_of(&hero.0);
    game.with(|s| s.record_input(&seat, suggester.prompt(), false));
    Ok(Some(suggester))
}

/// The Narrator, who hears the voice chosen at `seat`.
fn narrator(
    cast: &Cast,
    options: &LiveOptions,
    agents: &AgentWire,
    (seat, bestiary): (Option<&SeatHandle>, &[BestiaryEntry]),
) -> Result<ModelDm, String> {
    let ai_names: Vec<String> = cast.ai.iter().map(|(h, _, _)| h.0.clone()).collect();
    let mut config = ModelDmConfig::new(
        cast.human.as_ref().map(|h| h.0.as_str()),
        &ai_names,
        &options.dm.0,
        &options.dm.1,
    );
    config.hero = cast.heros_story();
    config.wire = Some(agents.clone());
    config.living_world = cast.campaign.is_some();
    config.bestiary = bestiary.to_vec();
    config.language = options.language;
    config.voice = seat.map(SeatHandle::voice);
    config.seat_ended = seat.map(SeatHandle::ended);
    ModelDm::new(config, &cast.pack, &cast.prompts)
}

/// The loop's options from the pack and the run's own settings, on top of the table's agents.
pub(crate) fn loop_options(
    cast: &Cast,
    options: &LiveOptions,
    mut lo: LoopOptions,
) -> Result<LoopOptions, String> {
    let adventure = &cast.pack.adventure;
    let scenes = &adventure.scenes;
    // A campaign goes wherever the road takes it, and ends on its own terms (AGT-80); a pack of
    // scenes ends once its last scene has loaded.
    if cast.campaign.is_none() {
        lo.finale = scenes.last().map(|s| s.id.clone());
        lo.road = Road {
            scenes: scenes.iter().map(|s| s.id.clone()).collect(),
            followed: adventure.then.is_some(),
            come_along: cast.pack.come_along.clone(),
        };
    }
    lo.rests = scenes
        .iter()
        .filter(|s| s.rest.is_some())
        .map(|s| s.id.clone())
        .collect::<HashSet<_>>();
    lo.stat_blocks = adventure.stat_blocks.clone();
    lo.text_scenes = TextSceneTerms::of_pack(&cast.pack.text_scenes, &adventure.npcs);
    lo.again = options.again.clone();
    lo.situation = lo.seat.is_some();
    lo.names = cast.names.clone();
    lo.cast = cast.seats.clone();
    lo.seating = cast.seating.clone();
    lo.route_line = cast.route_line.clone();
    lo.fallen_line = cast.fallen_line.clone();
    // A made hero comes to an adventure with what the one before gave (rule H5).
    lo.level_up_first = level_first(
        options.own.is_some(),
        options.reopen.is_some(),
        options.again.as_ref().map(|save| save.scene.as_str()),
        scenes.first().map(|s| s.id.as_str()),
    );
    lo.max_steps = options.max_steps;
    lo.stall_rounds = options.stall_rounds;
    lo.campaign = cast.campaign.as_ref().map(|c| CampaignLoop {
        // The whole party joins the caravan: the human first, then the AI players (TS `everyone`).
        party: cast
            .human
            .iter()
            .cloned()
            .chain(cast.ai.iter().map(|(h, _, _)| h.clone()))
            .collect(),
        day_limit: c.day_limit,
        on_night: None,
        keeps_party: options.party.is_some(),
        start_day: Some(c.start_day),
    });
    lo.pictures = cast.pictures_in(options.language)?;
    lo.map = cast.art.map.clone();
    lo.chapter = cast.art.chapter.clone();
    Ok(lo)
}

/// The last night's save: what the roster file holds if the save on exit fails.
type NightSave = Arc<std::sync::Mutex<Option<String>>>;

/// Saves the party after a night, and says so at the table.
fn save_each_night(
    party: Party,
    engine: &Arc<GameEngine>,
    game: &Arc<GameState>,
    run_id: &str,
    night_save: &NightSave,
) -> OnNight {
    let (engine, game, run_id) = (engine.clone(), game.clone(), run_id.to_owned());
    let night_save = night_save.clone();
    Arc::new(move || {
        let (party, engine, game, run_id, night_save) = (
            party.clone(),
            engine.clone(),
            game.clone(),
            run_id.clone(),
            night_save.clone(),
        );
        Box::pin(async move {
            let (kind, line) = match party.save(&engine, &run_id).await {
                Ok(sha) => {
                    let line = format!(
                        "the party saved as {} after the night: {}",
                        party.name,
                        &sha[..12]
                    );
                    *night_save.lock().unwrap_or_else(PoisonError::into_inner) = Some(sha);
                    (RecordKind::System, line)
                }
                Err(why) => (
                    RecordKind::Error,
                    format!("the party was not saved after the night: {why}"),
                ),
            };
            game.with(|s| s.log(kind, &line, "table", About::default()));
        })
    })
}

/// Ends the run on its time limit or an operator stop, at its next decision; a wake in flight
/// finishes or times out first.
struct Watcher {
    task: JoinHandle<()>,
    /// Set once the watcher ends the run: it then finishes, so the time limit's word reaches the
    /// phone's open ask.
    fired: Arc<AtomicBool>,
    /// A run that panics stops the watcher too, and with it the watcher's copy of the table, which
    /// holds the night save's party and so its lock.
    _abort: AbortOnDrop,
}

impl Watcher {
    fn start(
        table: &Arc<TableLoop>,
        options: &LiveOptions,
        asking: Option<SeatHandle>,
        agents: AgentWire,
        stop: CancellationToken,
    ) -> Self {
        let table = table.clone();
        let (limit, language) = (options.time_limit, options.language);
        let idle = asking.as_ref().map(SeatHandle::idle);
        let fired = Arc::new(AtomicBool::new(false));
        let ended_it = fired.clone();
        let task = tokio::spawn(async move {
            let time_up = async {
                if limit.is_zero() {
                    std::future::pending::<()>().await;
                }
                played(limit, idle).await;
            };
            tokio::select! {
                () = stop.cancelled() => {
                    ended_it.store(true, Ordering::SeqCst);
                    table.end("the table was stopped", Some(StopKind::Operator));
                    agents.stop_waiting();
                }
                () = time_up => {
                    ended_it.store(true, Ordering::SeqCst);
                    let minutes = limit.as_secs() / 60;
                    table.end(&format!("the {minutes}-minute time limit"), Some(StopKind::TimeLimit));
                    agents.stop_waiting();
                    // An open ask ends now, as TS's `stopAsking` ends it: nobody need answer it
                    // for the run to stop.
                    if let Some(seat) = asking {
                        let why = crate::words::Ui(language).time_limit(i64::try_from(minutes).unwrap_or(i64::MAX));
                        seat.stop_asking(Some(why)).await;
                    }
                }
            }
        });
        Watcher {
            _abort: AbortOnDrop(task.abort_handle()),
            task,
            fired,
        }
    }

    /// The watcher goes before the run ends, and its copy of the table with it: one that ended the
    /// run first tells an open ask why (for a few seconds at most), one that didn't is stopped.
    async fn end(mut self, run_dir: &Path) {
        if !self.fired.load(Ordering::SeqCst) {
            self.task.abort();
        }
        let joined = match tokio::time::timeout(Duration::from_secs(10), &mut self.task).await {
            Ok(joined) => joined,
            Err(_) => {
                self.task.abort();
                (&mut self.task).await
            }
        };
        if let Err(e) = joined
            && e.is_panic()
        {
            eprintln!("{}: the stop watcher panicked: {e}", run_dir.display());
        }
    }
}

/// What a hand-off did with the party's file, when one was tried: the run's own save on exit
/// goes by it.
enum Hand {
    /// Saved, under this sha256: the adventure that follows starts from it.
    Saved(String),
    /// Not written: the adventure that follows did not take the party, for this reason, and the
    /// file stays as it was (prologue party design §6).
    Refused(String),
}

/// A game's hand-off, once it was tried.
type Handed = Arc<Mutex<Option<Hand>>>;

/// The adventure that follows `cast`'s at the same table, for a made hero's own party (rule H3
/// of `docs/design/prologue-party-and-handoff-design.md`): its title, and what must hold before
/// the seat is told of it. The next adventure's first scene stands the party as the engine
/// holds it, and only then is the party's file written: the next adventure never opens without
/// the roster, and one that does not take it leaves the file as it was (§6).
fn next_of(
    cast: &Cast,
    options: &LiveOptions,
    engine: &Arc<GameEngine>,
    run_id: &str,
    handed: &Handed,
) -> Option<Then> {
    let (hero, party) = (options.own.clone()?, options.party.clone()?);
    let at = match cast.human {
        Some(_) => HeroAt::Phone,
        None => HeroAt::AiSeat,
    };
    let then = cast.pack.adventure.then.clone()?;
    let title = cast.then_title_in(options.language)?;
    let (repo, language) = (cast.repo.clone(), options.language);
    let (engine, run_id, handed) = (engine.clone(), run_id.to_owned(), handed.clone());
    let ready: Ready = Arc::new(move || {
        let (hero, party, then, repo) = (hero.clone(), party.clone(), then.clone(), repo.clone());
        let (engine, run_id, handed) = (engine.clone(), run_id.clone(), handed.clone());
        Box::pin(async move {
            let next = (then.as_str(), hero.as_str(), at);
            let on = hands_on(&repo, next, &party, &engine, &run_id, language).await;
            let hand = match &on {
                Ok(sha) => Some(Hand::Saved(sha.clone())),
                Err(NoNext::NotTaken(why)) => Some(Hand::Refused(why.clone())),
                Err(NoNext::NotSaved(_)) => None,
            };
            *handed.lock().unwrap_or_else(PoisonError::into_inner) = hand;
            on.map(|_| ())
        })
    });
    Some(Then { title, ready })
}

/// Hands `party` on to the adventure `then`, where `hero` sits `at` their seat, as `engine` holds it at the end
/// of a run: that adventure's first scene stands the party first, and only then is the party's
/// file written. A party the adventure does not take leaves the file as it was (prologue party
/// design §6). Gives the sha256 of the file it wrote.
pub async fn hands_on(
    repo: &Path,
    (then, hero, at): (&str, &str, HeroAt),
    party: &Party,
    engine: &GameEngine,
    run_id: &str,
    language: Language,
) -> Result<String, NoNext> {
    let held = crate::roster::held_by(engine).await;
    let roster = held.map_err(NoNext::NotSaved)?;
    let offered = party.holding(roster.clone());
    let taken = takes(repo, (then, hero, at), &offered, language).await;
    taken.map_err(NoNext::NotTaken)?;
    party.write(&roster, run_id).map_err(NoNext::NotSaved)
}

/// Checks that the adventure `then` takes `hero`'s party with the roster `party` holds, as that
/// adventure's own start will: its cast, the engine's session from the roster, and nobody at the
/// seats of its dead.
pub async fn takes(
    repo: &Path,
    (then, hero, at): (&str, &str, HeroAt),
    party: &Party,
    language: Language,
) -> Result<(), String> {
    let cast = cast_hero_without(repo, then, (hero, at), NOBODY_DEAD)?;
    let empty = check_party(&cast, party).await?;
    if !empty.is_empty() {
        cast_hero_without(repo, then, (hero, at), (&empty, language))?;
    }
    Ok(())
}

/// The party's save as the run `run` ends, begun or not, and its record. The party is saved on
/// every exit (API-45): the end, the time limit, a stop, a crash the engine lived through. One
/// that took the engine down leaves the saved roster as it was, and so does a run that never
/// began (its first scene or its campaign refused): the engine would save the party without the
/// journey it was loaded with. A hand-off's own save stands, and a party the adventure that
/// follows did not take is not written (prologue party design §6).
async fn save_at_exit(
    hand: Option<Hand>,
    (run_id, began): (&str, bool),
    party: &Party,
    engine: &GameEngine,
    roster: &mut RosterRecord,
    night_save: &NightSave,
) {
    match hand {
        // The save the adventure that follows starts from.
        Some(Hand::Saved(sha)) => roster.saved_sha256 = Some(sha),
        Some(Hand::Refused(why)) => {
            roster.not_saved = Some(format!(
                "the adventure that follows did not take the party, so the saved party stays as it was: {why}"
            ));
        }
        None if began => save_party(party, engine, run_id, roster, night_save).await,
        None => {
            let why = "the run ended before it began, so the saved party stays as it was";
            roster.not_saved = Some(why.into());
        }
    }
}

/// Saves the party as the run ends, and records it.
async fn save_party(
    party: &Party,
    engine: &GameEngine,
    run_id: &str,
    roster: &mut RosterRecord,
    night_save: &NightSave,
) {
    match party.save(engine, run_id).await {
        Ok(sha) => roster.saved_sha256 = Some(sha),
        Err(why) => {
            roster.not_saved = Some(why);
            // A night's save still stands in the file: the record names it apart.
            roster.night_sha256 = night_save
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
        }
    }
}

/// How the run ended, in its record.
fn record_end(record: &mut RunRecord, report: &Result<RunReport, String>, adventure: &Adventure) {
    match report {
        Ok(report) => {
            record.ended = Some(report.ended.clone());
            record.stop = report.stop;
            record.scenes = scene_records(adventure, &report.scene_times);
            // The days the run played, from the engine's clock (TS `run.campaignDays`).
            if let (Some(campaign), Some(days)) = (&mut record.campaign, &report.campaign_days) {
                campaign.start_day = days.start;
                campaign.day_limit = days.last;
            }
        }
        Err(e) => {
            record.ended = Some(format!("the run failed: {e}"));
            record.stop = Some(StopKind::Crash);
        }
    }
}

/// A run whose own files broke counts as crashed, however it was played.
fn record_broken(record: &mut RunRecord, broke: &str) {
    let ended = record.ended.take().unwrap_or_default();
    record.ended = Some(format!("{ended}; {broke}"));
    record.stop = Some(StopKind::Crash);
}

/// The run's report, when it has one.
fn write_report(run_dir: &Path, report: &Result<RunReport, String>) -> Result<(), String> {
    let Ok(report) = report else {
        return Ok(());
    };
    let text = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    std::fs::write(run_dir.join("report.json"), text)
        .map_err(|e| format!("could not write the report: {e}"))
}

/// The run's record as it starts: what ran, who sits where, the plan and the limits.
fn run_record(
    cast: &Cast,
    options: &LiveOptions,
    run_dir: &Path,
    seed: u32,
) -> Result<RunRecord, String> {
    let build = run_record::build(
        &cast.repo,
        // The content root the pack is in: `<root>/scenarios/<adventure>`.
        cast.dir
            .parent()
            .and_then(Path::parent)
            .unwrap_or(&cast.dir),
    );
    let (started_at, openings) = match &options.reopen {
        None => (nat20_runtime::now_iso(), Vec::new()),
        Some(save) => run_record::opened_again(run_dir, save.beat)?,
    };
    let adventure: Vec<String> = cast
        .pack
        .adventure
        .scenes
        .iter()
        .map(|s| s.id.clone())
        .collect();
    Ok(RunRecord {
        run_format: RUN_FORMAT,
        run_id: run_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        command: "nat20 new".into(),
        account: options.account.clone(),
        profile: None,
        settings: settings(cast, options),
        build,
        seed,
        seats: Seats {
            human: cast.human.as_ref().map(|h| h.0.clone()),
            ai: cast.ai.iter().map(|(h, _, _)| h.0.clone()).collect(),
        },
        plan: adventure.clone(),
        adventure,
        // Rounded up: TS readers take 0 for no limit.
        time_limit_min: options.time_limit.as_secs().div_ceil(60),
        scenes: Vec::new(),
        started_at,
        openings,
        ended_at: None,
        ended: None,
        stop: None,
        campaign: cast.campaign.as_ref().map(|c| CampaignRecord {
            start_day: c.start_day,
            day_limit: c.day_limit,
        }),
        roster: None,
    })
}

/// The settings as TS's run record names them: the pack's absolute folder (TS readers resolve it
/// from their own working directory), the seed only when one was given (a fresh one is random,
/// and the record's top-level `seed` keeps it), and each agent's model and effort.
fn settings(cast: &Cast, options: &LiveOptions) -> Value {
    let pack = std::fs::canonicalize(&cast.dir).unwrap_or_else(|_| cast.dir.clone());
    let mut settings = json!({
        "pack": {"value": pack.display().to_string(), "from": "flag"},
        "dm-model": {"value": options.dm.0, "from": "default"},
        "dm-effort": {"value": options.dm.1, "from": "default"},
        "player-model": {"value": options.players.0, "from": "default"},
        "effort": {"value": options.players.1, "from": "default"},
    });
    if let (Some(_), Some((model, effort))) = (&cast.human, &options.suggest) {
        settings["suggest-model"] = json!({"value": model, "from": "default"});
        settings["suggest-effort"] = json!({"value": effort, "from": "default"});
    }
    if options.language != Language::En {
        settings["lang"] = json!({"value": options.language, "from": "flag"});
    }
    if let Some(seed) = options.seed {
        settings["seed"] = json!({"value": seed, "from": "flag"});
    }
    settings
}

/// Each scene played with the pack's time target.
fn scene_records(adventure: &Adventure, times: &[SceneTime]) -> Vec<SceneRecord> {
    times
        .iter()
        .map(|t| SceneRecord {
            target_minutes: adventure
                .scenes
                .iter()
                .find(|s| s.id == t.id)
                .and_then(|s| s.target_minutes),
            time: t.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::PeopleMet;
    use crate::responses::{FakeTransport, ScriptedAnswer};
    use crate::roster::PartyChoice;
    use nat20_api_contract::CreatureObserved;
    use nat20_runtime::CallItem;
    use nat20_seat_contract::PersonState;

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Rule H5 where a story starts again: the start of the adventure's first scene was kept
    /// before the owed level was asked, so a story that starts again there is asked it; one
    /// that goes on from its exact save or starts again at a later scene is not.
    #[test]
    fn the_owed_level_is_asked_again_at_the_first_scenes_start() {
        let first = Some("s1_green");
        assert!(level_first(true, false, None, first), "a new story");
        assert!(
            level_first(true, false, first, first),
            "the first scene again"
        );
        assert!(
            !level_first(true, false, Some("s2_lane"), first),
            "a later one"
        );
        assert!(!level_first(true, true, None, first), "its exact save");
        assert!(
            !level_first(false, false, None, first),
            "no party of the hero's own"
        );
    }

    /// A run that told its seat of the adventure that follows and then could not be written
    /// whole fails, and its failure names that adventure for the table to take back.
    #[test]
    fn a_run_that_fails_after_the_hand_off_names_what_it_told() {
        let ok = || Ok::<(), String>(());
        assert!(closed(None, [ok(), ok(), ok(), ok()]).is_ok());
        let failed = closed(None, [ok(), ok(), Err("report.json".into()), ok()]);
        assert_eq!(failed.expect_err("it failed").then, None);
        let mill = Some("The Silent Mill");
        assert!(closed(mill, [ok(), ok(), ok(), ok()]).is_ok());
        let failed = closed(
            mill,
            [ok(), Err("the log".into()), Err("later".into()), ok()],
        )
        .expect_err("it failed");
        assert_eq!(failed.why, "the log");
        assert_eq!(failed.then.as_deref(), mill);
        assert!(!failed.outdated);
    }

    /// An all-AI table plays on TS's unattended efforts, a phone's table on low with
    /// every agent on Sol; its run record says so.
    #[test]
    fn only_a_humans_table_plays_on_sol() {
        let ai = LiveOptions::for_seat(false);
        assert_eq!((ai.dm.1.as_str(), ai.players.1.as_str()), ("low", "medium"));
        assert_eq!((ai.dm.0.as_str(), ai.players.0.as_str()), (MODEL, MODEL));
        let phone = LiveOptions::for_seat(true);
        assert_eq!(
            (phone.dm.1.as_str(), phone.players.1.as_str()),
            ("low", "low")
        );
        assert_eq!(
            (phone.dm.0.as_str(), phone.players.0.as_str()),
            ("gpt-6.2-sol", "gpt-6.2-sol")
        );
        let (model, effort) = phone.suggest.as_ref().expect("a human gets moves");
        assert_eq!((model.as_str(), effort.as_str()), ("gpt-6.2-sol", "low"));
        let mill = cast(&repo(), "the_silent_mill", true).expect("the cast");
        let said = settings(&mill, &phone);
        assert_eq!(said["dm-model"]["value"], "gpt-6.2-sol");
        assert_eq!(said["player-model"]["value"], "gpt-6.2-sol");
        assert_eq!(ai.time_limit, phone.time_limit);
    }

    /// The run of 2026-12-25 ended in its second fight round after eighteen minutes of play: the
    /// limit had counted the hour and a half the phone lay on the opening. The table's own minutes
    /// count, the human's don't (AGT-196).
    #[tokio::test(start_paused = true)]
    async fn the_time_limit_leaves_out_the_wait_for_the_human() {
        let minutes = |n: u64| Duration::from_secs(n * 60);
        let (idle, seen) = watch::channel(true);
        let start = Instant::now();
        let run = tokio::spawn(played(minutes(120), Some(seen)));
        tokio::time::sleep(minutes(96)).await;
        idle.send_replace(false);
        tokio::time::sleep(minutes(50)).await;
        idle.send_replace(true);
        tokio::time::sleep(minutes(600)).await;
        assert!(!run.is_finished(), "fifty minutes played");
        idle.send_replace(false);
        run.await.expect("the limit");
        assert_eq!(start.elapsed().as_secs() / 60, 96 + 600 + 120);
    }

    /// With no human every minute counts, and so does each one after the seat has ended.
    #[tokio::test(start_paused = true)]
    async fn the_time_limit_counts_every_minute_with_nobody_to_wait_for() {
        let limit = Duration::from_secs(120 * 60);
        let start = Instant::now();
        played(limit, None).await;
        assert_eq!(start.elapsed().as_secs(), limit.as_secs());
        let (idle, seen) = watch::channel(true);
        drop(idle);
        played(limit, Some(seen)).await;
        assert_eq!(start.elapsed().as_secs(), 2 * limit.as_secs());
    }

    /// A Russian run names its places in Russian, an English one in English (Stas's phone run of
    /// 2026-12-23 showed "Wendford green" over a Russian story).
    #[test]
    fn a_russian_run_names_its_places_in_russian() {
        let mill = cast(&repo(), "the_silent_mill", true).expect("the cast");
        let name = |language| {
            let pictures = mill.pictures_in(language).expect("the pictures");
            pictures["s1_village_green"].name.clone()
        };
        assert_eq!(name(Language::En), "Wendford green");
        assert_eq!(name(Language::Ru), "Площадь в Вендфорде");
        let unseated = cast(&repo(), "the_silent_mill", false).expect("the cast");
        assert!(unseated.pictures_in(Language::Ru).expect("none").is_empty());
    }

    /// The Mill's people book carries the party's names and looks and the pack's named people,
    /// so the People page has the companions and the reeve (the phone run of 2026-12-13 showed
    /// it empty).
    #[test]
    fn the_mill_has_a_people_book() {
        let mill = cast(&repo(), "the_silent_mill", true).expect("the cast");
        let book = people_book(&mill, Language::En).expect("the book");
        let kit = book.party.iter().find(|p| p.handle == "kit").expect("kit");
        assert_eq!(kit.names.first().map(String::as_str), Some("Kit"));
        assert!(kit.look.as_deref().is_some_and(|l| !l.is_empty()));
        assert_eq!(book.party.len(), 4);
        let reeve = book
            .npcs
            .iter()
            .find(|n| n.id == "osric_hale")
            .expect("the reeve");
        assert!(!reeve.names.is_empty());
        let names = SeatNames::new(Language::En, Vec::new(), book);
        assert_eq!(names.person("kit"), "Kit");
    }

    /// The People page as `names` has it, with `others` in the human's sight: each name, state and
    /// last place.
    fn listed(
        met: &mut PeopleMet,
        names: &SeatNames,
        others: &[(&str, &str)],
    ) -> Vec<(String, PersonState, Option<String>)> {
        let seen: Vec<CreatureObserved> = others
            .iter()
            .map(|(handle, health)| {
                serde_json::from_value(serde_json::json!({
                    "handle": handle, "name": "Goblin", "side": "hostile", "conditions": [],
                    "position_ft": {"x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0}, "distance_ft": 5.0,
                    "health": health,
                }))
                .expect("a creature")
            })
            .collect();
        met.sees_creatures(&names.people, &seen);
        let page = met.listed(names, &seen).into_iter();
        page.map(|p| (p.name, p.state, p.last_seen)).collect()
    }

    fn happens(met: &mut PeopleMet, names: &SeatNames, event: Value) {
        met.happened(
            &names.people,
            &serde_json::from_value(event).expect("an event"),
        );
    }

    fn opens(met: &mut PeopleMet, names: &SeatNames, scene: &str) {
        let event =
            serde_json::json!({"kind": "scene_loaded", "scene_id": scene, "mode": "explore"});
        happens(met, names, event);
    }

    fn mill_names() -> SeatNames {
        let mill = cast(&repo(), "the_silent_mill", true).expect("the cast");
        let ru = mill.seat_ru_names(Language::Ru).expect("the names");
        let book = people_book(&mill, Language::Ru).expect("the book");
        SeatNames::new(Language::Ru, ru, book)
    }

    fn person(
        name: &str,
        state: PersonState,
        last: Option<&str>,
    ) -> (String, PersonState, Option<String>) {
        (name.to_owned(), state, last.map(str::to_owned))
    }

    /// Stas's game of 2027-01-01 (AGT-217): the page listed neither Wenna nor Gritch nor Snitt,
    /// for the Mill has no world that keeps whom the party met.
    #[test]
    fn the_mill_keeps_whom_the_party_met() {
        let (names, mut met) = (mill_names(), PeopleMet::default());
        let (names, met) = (&names, &mut met);

        opens(met, names, "s1_village_green");
        assert!(listed(met, names, &[]).is_empty(), "nobody is met yet");
        met.told(
            &names.people,
            "Осрик говорит, что Венна не вернулась с мельницы.",
        );
        let page = listed(met, names, &[("osric_hale", "unhurt")]);
        let osric = person("Осрик Хейл", PersonState::Here, None);
        let wenna = person("Венна Торн", PersonState::Heard, None);
        assert_eq!(page, [osric, wenna]);

        opens(met, names, "s5_mill_cellar");
        let page = listed(
            met,
            names,
            &[("boss", "unhurt"), ("wenna_thorne", "unhurt")],
        );
        assert!(
            page.iter().all(|p| p.0 != "Гритч"),
            "a name nobody told: {page:?}"
        );
        assert_eq!(page.len(), 3, "{page:?}");
        met.told(
            &names.people,
            "Венна дёргает верёвку. «Гритч!» — кричит гоблин.",
        );
        let page = listed(met, names, &[("boss", "down"), ("wenna_thorne", "unhurt")]);
        let green = names.people.places["s1_village_green"].clone();
        let cellar = names.people.places["s5_mill_cellar"].clone();
        let osric = person("Осрик Хейл", PersonState::Elsewhere, Some(&green));
        let wenna = person("Венна Торн", PersonState::Here, None);
        let gritch = person("Гритч", PersonState::Unconscious, None);
        assert_eq!(page, [osric.clone(), wenna, gritch]);

        opens(met, names, "s3_mill_yard");
        let gave_up = serde_json::json!({"kind": "surrendered", "handles": ["goblin_2"]});
        happens(met, names, gave_up);
        met.told(&names.people, "— Снитт, — называет он себя.");
        let page = listed(met, names, &[("goblin_1", "down"), ("goblin_2", "unhurt")]);
        let wenna = person("Венна Торн", PersonState::Elsewhere, Some(&cellar));
        let gritch = person("Гритч", PersonState::Elsewhere, Some(&cellar));
        let snitt = person("Снитт", PersonState::Here, None);
        assert_eq!(page, [osric.clone(), wenna.clone(), snitt, gritch.clone()]);

        let dies = serde_json::json!({"kind": "life_state", "target": "goblin_2", "state": "dead"});
        happens(met, names, dies);
        let page = listed(met, names, &[("goblin_2", "down")]);
        let snitt = person("Снитт", PersonState::Dead, None);
        assert_eq!(page, [osric, wenna, snitt, gritch]);
    }

    /// Foes give up one by one (API-131): the first is Snitt and stays Snitt when another follows,
    /// unless he died before he said who he was.
    #[test]
    fn the_first_goblin_who_gives_up_stays_snitt() {
        let (names, mut met) = (mill_names(), PeopleMet::default());
        opens(&mut met, &names, "s3_mill_yard");
        let yields = |who: &str| serde_json::json!({"kind": "surrendered", "handles": [who]});
        let dies = serde_json::json!({"kind": "life_state", "target": "goblin_3", "state": "dead"});
        happens(&mut met, &names, yields("goblin_3"));
        happens(&mut met, &names, dies);
        happens(&mut met, &names, yields("goblin_2"));
        happens(&mut met, &names, yields("goblin_1"));
        met.told(&names.people, "— Снитт, — называет он себя.");
        let here = person("Снитт", PersonState::Here, None);
        let page = listed(&mut met, &names, &[("goblin_2", "unhurt")]);
        assert_eq!(page, [here]);
        let other = met.turns_out("snitt", "goblin_1").expect_err("one body");
        assert!(other.contains("goblin_2"), "{other}");
    }

    /// A goblin knocked out and spared gives no surrender: Snitt is only a name until he is the
    /// one goblin left. The party takes him along, and a creature that another scene gives his
    /// handle to is not him.
    #[test]
    fn the_mill_knows_a_spared_goblin_by_who_is_left() {
        let (mut names, mut met) = (mill_names(), PeopleMet::default());
        opens(&mut met, &names, "s3_mill_yard");
        met.told(&names.people, "— Снитт, — называет он себя.");
        let two = [("goblin_1", "down"), ("goblin_2", "bloodied")];
        let snitt = |state| person("Снитт", state, None);
        let heard = listed(&mut met, &names, &two);
        assert_eq!(heard, [snitt(PersonState::Heard)]);
        let dies = serde_json::json!({"kind": "life_state", "target": "goblin_1", "state": "dead"});
        happens(&mut met, &names, dies.clone());
        assert_eq!(listed(&mut met, &names, &two), [snitt(PersonState::Here)]);

        opens(&mut met, &names, "s4_captured_goblin");
        let along = listed(&mut met, &names, &[("goblin_2", "bloodied")]);
        assert_eq!(along, [snitt(PersonState::Here)]);

        let own = names.people.own.get_mut("s6_wrap_up").expect("the scene");
        own.push("goblin_2".into());
        opens(&mut met, &names, "s6_wrap_up");
        let other =
            serde_json::json!({"kind": "life_state", "target": "goblin_2", "state": "dead"});
        happens(&mut met, &names, other);
        let page = listed(&mut met, &names, &[("goblin_2", "down")]);
        let storeroom = names.people.places["s4_captured_goblin"].clone();
        assert_eq!(
            page,
            [person("Снитт", PersonState::Elsewhere, Some(&storeroom))]
        );
    }

    /// A goblin who gave up and named himself to nobody stays a goblin on the page, also when a
    /// later scene gives his handle to another.
    #[test]
    fn a_person_nobody_named_stays_the_creature_they_looked_like() {
        let (mut names, mut met) = (mill_names(), PeopleMet::default());
        opens(&mut met, &names, "s3_mill_yard");
        let gave_up = serde_json::json!({"kind": "surrendered", "handles": ["goblin_2"]});
        happens(&mut met, &names, gave_up);
        let here = listed(&mut met, &names, &[("goblin_2", "bloodied")]);
        let goblin = names.person("goblin_2");
        assert_eq!(here, [person(&goblin, PersonState::Here, None)]);

        let own = names.people.own.get_mut("s6_wrap_up").expect("the scene");
        own.push("goblin_2".into());
        opens(&mut met, &names, "s6_wrap_up");
        listed(&mut met, &names, &[("goblin_2", "unhurt")]);
        let page = met.listed(&names, &[]);
        assert_eq!(page.len(), 1, "{page:?}");
        assert_eq!(page[0].state, PersonState::Elsewhere);
        assert_eq!((&*page[0].id, &page[0].name), ("goblin_2", &goblin));
        assert!(page[0].forms.is_empty(), "{page:?}");
    }

    fn seats(party: &[&str], human: Option<&str>) -> TableSeats {
        TableSeats {
            party: party.iter().map(|p| (*p).to_string()).collect(),
            human: human.map(str::to_string),
        }
    }

    /// A table named on the play command seats in its order, the human where it says (MAP-47).
    #[test]
    fn a_named_table_seats_in_its_order() {
        let table = seats(&["kit", "ilsa", "bren", "torva"], Some("kit"));
        let mill = cast_seated(&repo(), "the_silent_mill", true, Some(&table)).expect("the cast");
        assert_eq!(mill.human.as_ref().map(|h| h.0.as_str()), Some("kit"));
        let ai: Vec<&str> = mill.ai.iter().map(|(h, _, _)| h.0.as_str()).collect();
        assert_eq!(ai, ["ilsa", "bren", "torva"]);
        let party: Vec<&str> = mill
            .pack
            .adventure
            .party
            .iter()
            .map(|p| p.handle.as_str())
            .collect();
        assert_eq!(party, ["kit", "ilsa", "bren", "torva"]);
        // Bren's AI player plays by his own card.
        let bren = mill
            .ai
            .iter()
            .find(|(h, _, _)| h.0 == "bren")
            .expect("bren");
        assert!(bren.1.starts_with("# Bren"), "{}", bren.1);
    }

    /// A table that names nobody, a character twice, a name that isn't one, someone not in
    /// `characters/`, a human not at the table, or leaves out one the first scene stands, is
    /// refused in one plain line before anything is read.
    #[test]
    fn a_bad_table_is_refused() {
        let refused = |table: TableSeats| {
            cast_seated(&repo(), "the_silent_mill", true, Some(&table))
                .err()
                .expect("refused")
        };
        let all = ["bren", "torva", "kit", "ilsa"];
        assert!(refused(seats(&[], None)).contains("names nobody"));
        assert!(refused(seats(&["bren", "bren"], Some("bren"))).contains("bren twice"));
        assert!(refused(seats(&["../worlds"], None)).contains("not a character's name"));
        assert!(refused(seats(&["templates"], None)).contains("no character templates"));
        assert!(refused(seats(&all, Some("rufus"))).contains("rufus is not at the table"));
        assert!(
            refused(seats(&["bren", "torva", "kit"], Some("bren"))).contains("leaves ilsa out")
        );
    }

    /// A character the first scene doesn't stand, or stands built from another build, is refused.
    #[test]
    fn a_character_the_first_scene_lacks_is_refused() {
        let dir = std::env::temp_dir().join(format!("nat20-stands-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        std::fs::write(dir.join("adventure.json"), r#"{"scenes": ["s"]}"#).unwrap();
        std::fs::write(
            dir.join("scenes").join("s.json"),
            r#"{"creatures": [
                {"handle": "bren", "pregen": "wizard_l2"},
                {"handle": "torva", "pregen": "barbarian_l2"}
            ]}"#,
        )
        .unwrap();
        let table = |party: &[&str]| characters::Table {
            party: party.iter().map(|p| (*p).to_string()).collect(),
            human: None,
            stands_in: BTreeMap::new(),
        };
        let lacks = stands_the_table(&dir, &table(&["torva", "ilsa"])).unwrap_err();
        assert!(lacks.contains("Ilsa doesn't stand"), "{lacks}");
        let other = stands_the_table(&dir, &table(&["torva", "bren"])).unwrap_err();
        assert!(other.contains("Bren doesn't stand"), "{other}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A Russian run of the Mill (CON-82) shows its Russian title and names, gives the seat the
    /// pack's Russian words, and gives the AI players the party's names and no NPC's; an English
    /// run keeps the card names and gives no Russian at all.
    #[test]
    fn the_mill_in_russian() {
        let seated = cast(&repo(), "the_silent_mill", true).expect("the cast");
        assert_eq!(seated.title_in(Language::Ru), "Тихая мельница");
        assert_eq!(seated.title_in(Language::En), "The Silent Mill");
        let ru = seated.seat_names_in(Language::Ru);
        assert_eq!(ru.get("kit").map(String::as_str), Some("Кит"));
        assert_eq!(seated.seat_names_in(Language::En), seated.seat_names());
        let words = seated.seat_ru_names(Language::Ru).expect("the words");
        assert_eq!(words.get("bren").map(String::as_str), Some("Брен"));
        assert!(words.contains_key("npc:osric_hale"), "{words:?}");
        assert!(words.keys().any(|k| k.starts_with("anchor:")), "{words:?}");
        assert!(seated.seat_ru_names(Language::En).expect("none").is_empty());
        let players = seated.player_names(Language::Ru).expect("the names");
        assert!(
            players.iter().any(|n| n.starts_with("ilsa: Ильза")),
            "{players:?}"
        );
        assert!(
            !players.iter().any(|n| n.starts_with("osric_hale")),
            "{players:?}"
        );
        assert!(seated.player_names(Language::En).expect("none").is_empty());
    }

    /// The Mill casts as its pack seats it: Bren the human's, the others AI players with a card
    /// and a class; with no human, Bren is an AI player too. A bad name never reaches the disk.
    #[test]
    fn the_mill_casts() {
        let seated = cast(&repo(), "the_silent_mill", true).expect("the cast");
        assert_eq!(seated.human, Some(Handle("bren".into())));
        assert!(
            seated
                .ai
                .iter()
                .all(|(h, card, class)| h.0 != "bren" && !card.is_empty() && !class.is_empty())
        );
        assert_eq!(seated.title(), "The Silent Mill");
        let all = cast(&repo(), "the_silent_mill", false).expect("the cast");
        assert_eq!(all.human, None);
        assert_eq!(all.ai.len(), seated.ai.len() + 1);
        assert_eq!(
            all.ai
                .iter()
                .find(|(h, _, _)| h.0 == "bren")
                .map(|(_, _, c)| c.as_str()),
            Some("fighter")
        );
        // A living-world pack casts with its campaign: it starts at its start place's scene.
        let wend = cast(&repo(), "fair_in_wend", true).expect("the cast");
        let campaign = wend.campaign.as_ref().expect("a campaign");
        assert!(
            wend.pack
                .adventure
                .scenes
                .iter()
                .any(|s| s.id == campaign.start_scene)
        );
        assert!(wend.human.is_some() && !wend.ai.is_empty());
        assert!(
            cast(&repo(), "the_silent_mill", true)
                .expect("the cast")
                .campaign
                .is_none()
        );
        for bad in ["", "../worlds", "The_Mill", "a/b"] {
            assert!(cast(&repo(), bad, true).is_err(), "{bad:?}");
        }
    }

    /// A saved party (API-45): a run on a roster with nothing saved starts the pack's party and
    /// saves it on exit; the next run plays on that file, its hash the one the chain logged.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_saved_party_is_saved_on_exit_and_played_on() {
        let root = std::env::temp_dir().join(format!("nat20-live-party-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let rosters = root.join("rosters");
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "The green is quiet."}]});
        let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item.clone()]}})
                    .to_string(),
            )],
            end: None,
        }));
        let run = |n: u32, choice: PartyChoice| {
            let (fake, rosters, dir) =
                (fake.clone(), rosters.clone(), root.join(format!("run{n}")));
            async move {
                let party = Party::open(&rosters, "mill-party", choice).expect("the party");
                let options = LiveOptions {
                    max_steps: 3,
                    time_limit: Duration::ZERO,
                    seed: Some(1),
                    party: Some(party),
                    ..LiveOptions::for_seat(false)
                };
                let cast = cast(&repo(), "the_silent_mill", false).expect("the cast");
                tokio::time::timeout(
                    Duration::from_secs(120),
                    play(
                        cast,
                        options,
                        &dir,
                        AgentWire::here(fake),
                        None,
                        CancellationToken::new(),
                    ),
                )
                .await
                .expect("the run ends")
                .expect("the run");
                let record: Value = serde_json::from_str(
                    &std::fs::read_to_string(dir.join("run.json")).expect("run.json"),
                )
                .expect("run.json reads");
                record["roster"].clone()
            }
        };
        // A party that was never saved starts as a new one, and is saved when the run ends.
        let first = run(1, PartyChoice::Continue).await;
        assert_eq!(first["name"], "mill-party");
        assert_eq!(first["party"], "new");
        assert_eq!(first["loaded_sha256"], Value::Null);
        let saved = first["saved_sha256"].as_str().expect("saved").to_owned();
        let file = std::fs::read_to_string(rosters.join("mill-party.json")).expect("the roster");
        assert!(file.contains("\"characters\""));
        // The next run plays on the party it saved, its file the one the chain logged.
        let second = run(2, PartyChoice::Continue).await;
        assert_eq!(second["party"], "continue");
        assert_eq!(second["loaded_sha256"], saved.as_str());
        assert_eq!(second["chain"], "held");
        assert!(second["saved_sha256"].is_string(), "{second}");
        let chain = std::fs::read_to_string(rosters.join("mill-party.chain.jsonl")).expect("chain");
        assert_eq!(chain.lines().count(), 2);
        let transcript =
            std::fs::read_to_string(root.join("run2/transcript.jsonl")).expect("transcript");
        assert!(
            transcript.contains("the party saved as mill-party: "),
            "{transcript}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An all-AI Mill on a model that only ever answers in words: the run starts, posts the
    /// Narrator's prompt with the pack in it, stops on its step limit and writes its folder.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_all_ai_game_plays_and_writes_its_folder() {
        let dir = std::env::temp_dir().join(format!("nat20-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "The green is quiet."}]});
        let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item.clone()]}})
                    .to_string(),
            )],
            end: None,
        }));
        let cast = cast(&repo(), "the_silent_mill", false).expect("the cast");
        let pack_text = cast.pack.text.clone();
        let options = LiveOptions {
            max_steps: 3,
            time_limit: Duration::ZERO,
            seed: Some(1),
            ..LiveOptions::for_seat(false)
        };
        let report = tokio::time::timeout(
            Duration::from_secs(120),
            play(
                cast,
                options,
                &dir,
                AgentWire::here(fake.clone()),
                None,
                CancellationToken::new(),
            ),
        )
        .await
        .expect("the run ends")
        .expect("the run");
        assert_eq!(report.stop, Some(StopKind::Stalled), "{}", report.ended);
        for file in [
            "transcript.jsonl",
            "inputs.jsonl",
            "session-log.jsonl",
            "report.json",
            "run.json",
            "engine-log.jsonl",
        ] {
            assert!(dir.join(file).is_file(), "{file}");
        }
        checked(&dir);
        let bodies = fake.bodies();
        assert!(
            bodies.iter().any(|b| b["instructions"]
                .as_str()
                .is_some_and(|i| i.ends_with(pack_text.as_str()))),
            "the Narrator's prompt closes with the pack"
        );
        assert!(bodies.iter().all(|b| b["model"] == MODEL));
        let effort = |b: &Value| b["reasoning"]["effort"].as_str().map(str::to_owned);
        let (narrator, players): (Vec<_>, Vec<_>) = bodies.iter().partition(|b| {
            b["instructions"]
                .as_str()
                .is_some_and(|i| i.ends_with(pack_text.as_str()))
        });
        assert!(narrator.iter().all(|b| effort(b).as_deref() == Some("low")));
        assert!(
            players
                .iter()
                .all(|b| effort(b).as_deref() == Some("medium"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A report that can't be written fails the run, and its run.json says it crashed, so no
    /// reader counts it as played through.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_report_that_cannot_be_written_ends_the_run_as_a_crash() {
        let dir =
            std::env::temp_dir().join(format!("nat20-live-unreported-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("report.json")).expect("the blocker");
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "The green is quiet."}]});
        let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item.clone()]}})
                    .to_string(),
            )],
            end: None,
        }));
        let cast = cast(&repo(), "the_silent_mill", false).expect("the cast");
        let options = LiveOptions {
            max_steps: 3,
            time_limit: Duration::ZERO,
            seed: Some(1),
            ..LiveOptions::default()
        };
        let played = tokio::time::timeout(
            Duration::from_secs(120),
            play(
                cast,
                options,
                &dir,
                AgentWire::here(fake),
                None,
                CancellationToken::new(),
            ),
        )
        .await
        .expect("the run ends");
        let failed = played.expect_err("the run fails");
        assert!(
            failed.why.contains("could not write the report"),
            "{failed}"
        );
        let record: Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("run.json")).expect("run.json"))
                .expect("run.json is JSON");
        assert_eq!(record["stop"], "crash");
        assert!(
            record["ended"]
                .as_str()
                .is_some_and(|e| e.contains("could not write the report")),
            "{}",
            record["ended"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What a run folder's `run.json` says: the seats, the end, the build and the pack. The roll
    /// audit and Dina's digest of the same folder are nat20-devkit's tests (`tests/live_run.rs`).
    fn checked(dir: &Path) {
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).expect(name);
        let record: Value = serde_json::from_str(&read("run.json")).expect("run.json");
        assert_eq!(record["run_format"], 1);
        assert_eq!(record["command"], "nat20 new");
        assert_eq!(record["seats"]["human"], Value::Null);
        assert!(record["ended"].is_string() && record["ended_at"].is_string());
        assert_eq!(
            record["build"]["table_commit"],
            crate::run_record::BUILD_COMMIT
        );
        assert!(record["settings"]["effort"]["value"].is_string());
        assert!(
            Path::new(
                record["settings"]["pack"]["value"]
                    .as_str()
                    .expect("the pack")
            )
            .is_absolute()
        );
    }

    /// An all-AI Fair in Wend on the same quiet model: the run starts the campaign at its start
    /// place, the Narrator and the players get the road tools, and the folder is written.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_all_ai_campaign_starts_on_the_road() {
        let dir = std::env::temp_dir().join(format!("nat20-live-wend-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "The fair is loud."}]});
        let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item.clone()]}})
                    .to_string(),
            )],
            end: None,
        }));
        let cast = cast(&repo(), "fair_in_wend", false).expect("the cast");
        let start = cast
            .campaign
            .as_ref()
            .expect("a campaign")
            .start_scene
            .clone();
        let options = LiveOptions {
            max_steps: 3,
            time_limit: Duration::ZERO,
            seed: Some(1),
            ..LiveOptions::for_seat(false)
        };
        let report = tokio::time::timeout(
            Duration::from_secs(120),
            play(
                cast,
                options,
                &dir,
                AgentWire::here(fake.clone()),
                None,
                CancellationToken::new(),
            ),
        )
        .await
        .expect("the run ends")
        .expect("the run");
        assert_eq!(report.stop, Some(StopKind::Stalled), "{}", report.ended);
        checked(&dir);
        let transcript =
            std::fs::read_to_string(dir.join("transcript.jsonl")).expect("the transcript");
        assert!(
            transcript.contains("campaign started: "),
            "the campaign started"
        );
        let log = std::fs::read_to_string(dir.join("session-log.jsonl")).expect("the session log");
        assert!(
            log.contains(&format!("\"scene_id\":\"{start}\"")),
            "at its start place's scene"
        );
        let tools = |b: &Value| -> Vec<String> {
            b["tools"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["name"].as_str().map(String::from))
                .collect()
        };
        let bodies = fake.bodies();
        assert!(
            bodies
                .iter()
                .any(|b| tools(b).contains(&"propose_road".into())),
            "the Narrator's road tools"
        );
        assert!(
            bodies.iter().any(|b| tools(b).contains(&"travel".into())),
            "the players' road tools"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
