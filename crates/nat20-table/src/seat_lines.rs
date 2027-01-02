// DEPRECATED(CON-87): drop the seat's sentences, `seat_line` and what only it reads, and the
// Russian words: the app writes its own lines from the events (N22, F08 dropped by Stas,
// 2026-12-11). Live code still reads `SeatNames`, `PeopleBook`, `line_key`, `Roll`, `roll_of`,
// `event_line` (transcripts and briefings), `your_line` and `coin_phrase`: move them out first.
//! An engine event as the human's seat reads it, in the run's language (TS
//! `game/src/table/seat-lines.ts` and the lines of `view.ts` it uses; Milestone 12, AGT-98;
//! CON-53). The wire stays English: the transcript, the logs and every prompt keep the engine's own
//! `text`. English returns the engine's line but for the lines AGT-98 changed; Russian writes every
//! event kind from its fields, and the match is whole, so a new kind fails the build and no English
//! line reaches a Russian seat unnoticed. `game/test/seat-lines-parity.test.ts` holds every line
//! against the TS seat.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use indexmap::IndexMap;

use nat20_api_contract::state::CombatOverReason;
use nat20_api_contract::{
    Ability, ArrivalPurse, AttunementEnd, Bond, CardTarget, CarriedItem, Coins,
    ConcentrationEndReason, Condition, DamagePart, DamageType, DiceRolled, Event, EventKind,
    Handle, LedgerGoods, LedgerReason, LeftHow, LifeState, Lodging, MarkKind, NightView, RestKind,
    RollKind, RollOutcome, RollView, Side, Skill, Watch, WorldPosition,
};
use nat20_seat_contract::Language;
use serde::{Deserialize, Serialize};

use crate::arrivals::Pronoun;
use crate::people::Stand;
use crate::words::{plural, skill_ru, titled};

/// The table's Russian words for engine ids (`ru/options.json`, beside this file).
#[derive(Debug, Default, Deserialize)]
pub struct RuDictionary {
    /// Option ids (`melee_attack/longsword`) to the option's name.
    pub options: HashMap<String, String>,
    /// Variant ids (`divine_spark/heal`) to the variant's name, beyond the skills.
    pub variants: HashMap<String, String>,
    /// Option ids to the rule's summary on the action card.
    pub summaries: HashMap<String, String>,
    /// Level-up choice ids (a spell, a feat, a skill) to the line under the choice (AGT-146).
    pub level_up: HashMap<String, String>,
    /// Spells, features, resources and effects by id; items are in `things/lines.json`.
    pub things: HashMap<String, String>,
    /// Creature kinds by the handle's stem (`wolf` for `wolf_2`) or the stat block's id.
    pub creatures: HashMap<String, String>,
}

/// The table's Russian words, read once. The file is built in, as TS reads it beside its code.
pub fn ru_dictionary() -> &'static RuDictionary {
    static DICTIONARY: OnceLock<RuDictionary> = OnceLock::new();
    DICTIONARY.get_or_init(|| {
        serde_json::from_str(include_str!("ru/options.json"))
            .expect("ru/options.json is the dictionary's shape")
    })
}

/// What a Russian seat calls a feature on the sheet and says of it (`ru/powers.json`, CHR-33).
#[derive(Debug, Deserialize)]
struct FeatureRu {
    /// Its name, where [`RuDictionary::things`] has none.
    name: Option<String>,
    /// What it does.
    line: String,
}

fn feature_ru(id: &str) -> Option<&'static FeatureRu> {
    #[derive(Deserialize)]
    struct Powers {
        features: HashMap<String, FeatureRu>,
    }
    static POWERS: OnceLock<Powers> = OnceLock::new();
    POWERS
        .get_or_init(|| {
            serde_json::from_str(include_str!("ru/powers.json"))
                .expect("ru/powers.json holds the features")
        })
        .features
        .get(id)
}

/// The id the level-up page offers a feat by (`warlock.invocation.devils_sight` is
/// `devils_sight`, `magic_initiate.cleric` is `magic_initiate_cleric`), whose words the
/// dictionary has.
fn feat_choice(id: &str) -> String {
    const LISTS: [&str; 4] = [
        "fighting_style.",
        "metamagic.",
        "warlock.invocation.",
        "wild_shape.",
    ];
    LISTS
        .iter()
        .find_map(|list| id.strip_prefix(list))
        .unwrap_or(id)
        .replace('.', "_")
}

/// The Russian words of an act the engine does not resolve, by the English ones it sends
/// (`ru/narrated.json`, CON-112). A spell's are in the dictionary, by its id.
fn narrated_ru(english: &str) -> Option<&'static str> {
    #[derive(Deserialize)]
    struct File {
        words: HashMap<String, String>,
    }
    static WORDS: OnceLock<HashMap<String, String>> = OnceLock::new();
    WORDS
        .get_or_init(|| {
            serde_json::from_str::<File>(include_str!("ru/narrated.json"))
                .expect("ru/narrated.json maps English words to Russian")
                .words
        })
        .get(english)
        .map(String::as_str)
}

/// An option's entry by its id. A listing tells a second option of one id apart with a number at
/// the end (`cast/healing_word/1/1`, the one that spends a slot): it is called the same.
fn by_option<'a, T>(map: &'a HashMap<String, T>, id: &str) -> Option<&'a T> {
    map.get(id).or_else(|| {
        let (same, number) = id.rsplit_once('/')?;
        number.parse::<u32>().ok()?;
        map.get(same)
    })
}

/// A weapon's attack with no line of its own, in Russian: what it is, then the weapon, which the
/// lines of things name (`melee_push_attack/warhammer` is «Удар с отбрасыванием (боевой молот)»).
/// A beast a Druid turned into strikes with what it has («Укус волка»). None for a weapon nobody
/// knows, such as a dire wolf's bite, and for any other option.
fn weapon_attack_ru(id: &str) -> Option<String> {
    let (attack, weapon) = id.rsplit_once('/')?;
    let beasts = crate::beasts::blow_ru(weapon);
    if let ("melee_attack" | "ranged_attack", Some((blow, _))) = (attack, &beasts) {
        return Some(blow.clone());
    }
    let act = match attack {
        "melee_attack" => "Удар",
        "melee_push_attack" => "Удар с отбрасыванием",
        "ranged_attack" if SHOOTS.iter().any(|w| weapon.contains(w)) => "Выстрел",
        "ranged_attack" => "Бросок",
        "ranged_push_attack" => "Выстрел с отбрасыванием",
        "cleave" => "Тем же взмахом",
        "opportunity_attack" => "Удар вдогонку",
        "barbarian/reckless_attack" => "Безрассудный удар",
        _ => return None,
    };
    let weapon = match beasts {
        Some((_, part)) => part.to_owned(),
        None => crate::things::name_of(weapon, Language::Ru)?.to_lowercase(),
    };
    Some(format!("{act} ({weapon})"))
}

/// The weapons that shoot; any other ranged attack is a throw.
const SHOOTS: [&str; 6] = ["bow", "sling", "blowgun", "musket", "pistol", "firearm"];

/// The spell an option casts: `bane` for `cast/bane/1`.
fn spell_of(option_id: &str) -> Option<&str> {
    option_id.strip_prefix("cast/")?.split('/').next()
}

/// A road card as the seat reads it: the card an event belongs to (the card named by the latest
/// `card_shown` at or before the event), with its choices' words in the run's language and the
/// own move's words, so advice names a choice, not its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardOnSeat {
    /// The card's id, from the Narrator's `card_shown`, when the seat saw it.
    pub id: Option<String>,
    /// Who decides it.
    pub target: CardTarget,
    /// The card's words in the run's language.
    pub text: String,
    /// Each choice's words by id, in the run's language.
    pub choices: HashMap<String, String>,
    /// The own move's words, when a player made one (`card_own_move`).
    pub own_move: Option<String>,
}

/// One of the party in the people book: their names and looks from `campaign.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct PartyPerson {
    /// Their handle.
    pub handle: String,
    /// Every form of their name, the first as the seat names them.
    pub names: Vec<String>,
    /// How they look, in English.
    #[serde(default)]
    pub look: Option<String>,
    /// How they look, in Russian.
    #[serde(default)]
    pub look_ru: Option<String>,
    /// Their pronouns as the pack writes them (`she/her`).
    #[serde(default)]
    pub pronouns: Option<String>,
}

/// One of the pack's own people a scene places as a creature (`npc` on a scene creature).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct PackPerson {
    /// Their id, which is the creature's handle unless `stands` names another.
    pub id: String,
    /// Every form of their name.
    pub names: Vec<String>,
    /// How they look, in the run's language.
    #[serde(default)]
    pub look: Option<String>,
    /// The scenes that have them.
    #[serde(default)]
    pub stands: Vec<Stand>,
    /// The Narrator made them up (rule B4): they have no place in the pack.
    #[serde(default)]
    pub made_up: bool,
}

/// What the seat knows of people beyond the engine's view (AGT-107): the run-language lines the
/// engine sends in English, and the party's own forms and looks. A table with no campaign has
/// none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeopleBook {
    /// Each person's run-language lines, keyed by [`line_key`].
    pub lines: HashMap<String, String>,
    /// The party.
    pub party: Vec<PartyPerson>,
    /// The pack's own people.
    pub npcs: Vec<PackPerson>,
    /// Each scene's place, as the run's language names it.
    #[serde(default)]
    pub places: HashMap<String, String>,
    /// The handles each scene's file gives its own creatures, spawned ones too.
    #[serde(default)]
    pub own: HashMap<String, Vec<String>>,
}

/// The key of a person's line in the people book: the person and the engine's English line.
pub fn line_key(id: &str, en: &str) -> String {
    format!("{id}\u{0}{en}")
}

/// How the seat names things in one run: Russian names by id from the pack and the world.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeatNames {
    /// The run's language.
    pub language: Language,
    /// Russian names by id: party handles, `npc:<id>`, places, goods and anchors (`anchor:<id>`),
    /// in the order they came, as a JS `Map` keeps them.
    ru: IndexMap<String, String>,
    /// The people book.
    pub people: PeopleBook,
    /// The creatures standing in the seat's sight now, set each time its options are listed.
    standing: HashSet<String>,
}

/// `id` without its trailing `_<number>` groups: the kind of `draft_horse_1_2` is `draft_horse`.
fn kind_of(id: &str) -> &str {
    let mut end = id.len();
    loop {
        let head = &id[..end];
        let digits = head.bytes().rev().take_while(u8::is_ascii_digit).count();
        if digits == 0 || head.len() == digits || head.as_bytes()[head.len() - digits - 1] != b'_' {
            return head;
        }
        end = head.len() - digits - 1;
    }
}

/// `/^(.*?)(?:_(\d+))?$/`: the stem and the last `_<number>`, when there is one.
fn stem_of(id: &str) -> (&str, Option<&str>) {
    let digits = id.bytes().rev().take_while(u8::is_ascii_digit).count();
    if digits > 0 && id.len() > digits && id.as_bytes()[id.len() - digits - 1] == b'_' {
        let at = id.len() - digits;
        (&id[..at - 1], Some(&id[at..]))
    } else {
        (id, None)
    }
}

/// The first letter raised, as JS's `charAt(0).toUpperCase()` does.
fn raised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// The first letter lowered.
fn lower(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_lowercase().chain(chars).collect())
}

impl SeatNames {
    /// The names of a run in `language`, with the pack's Russian names and the people book.
    pub fn new(
        language: Language,
        ru: impl IntoIterator<Item = (String, String)>,
        people: PeopleBook,
    ) -> Self {
        Self {
            language,
            ru: ru.into_iter().collect(),
            people,
            standing: HashSet::new(),
        }
    }

    fn ru(&self) -> bool {
        self.language == Language::Ru
    }

    /// The creatures the seat sees standing now. A numbered one that stands alone of its kind
    /// loses its number («гоблин», not «гоблин 1»): numbers only tell foes apart (Stas,
    /// 2026-12-05).
    pub fn seeing(&mut self, handles: &[Handle]) {
        self.standing = handles.iter().map(|h| h.0.clone()).collect();
    }

    /// Whether `id` is the only standing creature of its kind.
    fn alone(&self, id: &str) -> bool {
        self.standing.contains(id)
            && self
                .standing
                .iter()
                .filter(|h| kind_of(h) == kind_of(id))
                .count()
                == 1
    }

    /// A creature the Narrator brought in with a name in the run's language: a Russian seat calls
    /// it so from now on.
    pub fn learn(&mut self, handle: &str, name: &str) {
        if self.ru() {
            self.ru.insert(handle.into(), name.into());
        }
    }

    /// A creature the Narrator brought in with no name, under a handle that doesn't say what it is
    /// (`big_one`): a Russian seat calls it by its kind, `monster`.
    pub fn learn_kind(&mut self, handle: &str, monster: &str) {
        let creatures = &ru_dictionary().creatures;
        let (stem, number) = stem_of(handle);
        if creatures.contains_key(stem) || creatures.contains_key(kind_of(stem)) {
            return;
        }
        if let Some(kind) = creatures.get(monster) {
            let name = number.map_or_else(|| kind.clone(), |n| format!("{kind} {n}"));
            self.learn(handle, &name);
        }
    }

    /// Every name the seat holds in the run's language, in the order they came (the describer's
    /// check, AGT-127).
    pub fn all(&self) -> Vec<String> {
        self.ru.values().cloned().collect()
    }

    /// A creature or a ledger holder: the party's names, an NPC's, a monster's kind and number
    /// («волк 2»). English names the party and the pack's people by their first name, a kind in
    /// words with its number («goblin 3», «goblin» once alone), and leaves ledger holders as they are.
    pub fn who(&self, id: &str) -> String {
        let (stem, own) = stem_of(id);
        let lone = own.is_some() && self.alone(id);
        let number = own.map(|own| self.number_of(id, own));
        if !self.ru() {
            return self.english(id, number.as_deref(), lone);
        }
        if let Some(named) = self.ru.get(id).filter(|n| !n.is_empty()) {
            return named.clone();
        }
        if id == "world" {
            return "мир".into();
        }
        if id.starts_with("wagon:") {
            return "обоз".into();
        }
        if let Some(place) = id.strip_prefix("market:") {
            return format!("рынок, {}", self.place(place, None));
        }
        if let Some(npc) = id.strip_prefix("npc:") {
            return titled(npc);
        }
        // A team animal's handle carries its wagon's number and its own (`draft_horse_1_2`): the
        // kind is the stem without them, and the seat names it by its own number.
        let creatures = &ru_dictionary().creatures;
        match creatures.get(stem).or_else(|| creatures.get(kind_of(stem))) {
            Some(kind) if !kind.is_empty() => match number {
                Some(number) if !lone => format!("{kind} {number}"),
                _ => kind.clone(),
            },
            _ => id.into(),
        }
    }

    /// The number a creature goes by: its own (`draft_horse_1_2` → «2»), or its wagon's and its
    /// own («1-2») while another standing creature of its kind has the same own number.
    fn number_of(&self, id: &str, own: &str) -> String {
        let kind = kind_of(id);
        let suffix = &id[kind.len()..];
        let same = self.standing.iter().any(|h| {
            h != id
                && h.strip_prefix(kind)
                    .is_some_and(|rest| rest.starts_with('_') && kind_of(rest).is_empty())
                && h.ends_with(&format!("_{own}"))
        });
        if same {
            suffix[1..].replace('_', "-")
        } else {
            own.into()
        }
    }

    /// A creature as an English seat names it (Stas, 2026-12-05: names, never handles).
    fn english(&self, id: &str, number: Option<&str>, lone: bool) -> String {
        if let Some(npc) = id.strip_prefix("npc:") {
            return titled(npc);
        }
        if id.contains(':') || id == "world" {
            return id.into();
        }
        let named = self
            .people
            .party
            .iter()
            .find(|p| p.handle == id)
            .and_then(|p| p.names.first())
            .or_else(|| {
                self.people
                    .npcs
                    .iter()
                    .find(|n| n.id == id)
                    .and_then(|n| n.names.first())
            })
            // TS's `if (named)`: an empty first name falls through to the kind.
            .filter(|n| !n.is_empty());
        if let Some(named) = named {
            return named.clone();
        }
        let kind = kind_of(id);
        if let Some(number) = number {
            let words = kind.replace('_', " ");
            return if lone {
                words
            } else {
                format!("{words} {number}")
            };
        }
        if ru_dictionary()
            .creatures
            .get(kind)
            .is_some_and(|k| !k.is_empty())
        {
            kind.replace('_', " ")
        } else {
            titled(id)
        }
    }

    /// Whether a word in an engine line is a creature's handle the seat should name.
    fn is_handle(&self, word: &str) -> bool {
        if self.standing.contains(word)
            || self.people.party.iter().any(|p| p.handle == word)
            || self.people.npcs.iter().any(|n| n.id == word)
        {
            return true;
        }
        // `/^([a-z][a-z_]*?)(?:_\d+)+$/`
        let kind = kind_of(word);
        kind.len() < word.len()
            && kind.starts_with(|c: char| c.is_ascii_lowercase())
            && kind.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
            && ru_dictionary().creatures.contains_key(kind)
    }

    /// An engine line with every creature handle in it named as the seat names it, its first
    /// letter raised. A handle is a whole ASCII word (JS's `\b[a-z][a-z0-9_]*\b`).
    pub fn named(&self, text: &str) -> String {
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find(is_word) {
            out.push_str(&rest[..start]);
            let run = &rest[start..];
            let end = run.find(|c: char| !is_word(c)).unwrap_or(run.len());
            let word = &run[..end];
            let candidate = word.starts_with(|c: char| c.is_ascii_lowercase())
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
            if candidate && self.is_handle(word) {
                out.push_str(&self.who(word));
            } else {
                out.push_str(word);
            }
            rest = &run[end..];
        }
        out.push_str(rest);
        raised(&out)
    }

    /// A party member as the seat's sentences start with it: "Bren", «Брен».
    pub fn person(&self, id: &str) -> String {
        raised(&self.who(id))
    }

    /// How the lines speak of a party member, when the pack says.
    pub fn pronoun(&self, id: &str) -> Option<Pronoun> {
        let person = self.people.party.iter().find(|p| p.handle == id)?;
        match person.pronouns.as_deref()?.split('/').next()? {
            "he" => Some(Pronoun::He),
            "she" => Some(Pronoun::She),
            _ => Some(Pronoun::They),
        }
    }

    /// A list of creatures.
    pub fn list(&self, ids: &[Handle]) -> String {
        ids.iter()
            .map(|id| self.who(&id.0))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// A place on the map; `name` is the world's English name, when the caller has it.
    pub fn place(&self, id: &str, name: Option<&str>) -> String {
        self.ru()
            .then(|| self.ru.get(id).cloned())
            .flatten()
            .or_else(|| name.map(String::from))
            .unwrap_or_else(|| id.replace('_', " "))
    }

    /// A good the caravan carries.
    pub fn good(&self, id: &str) -> String {
        self.ru()
            .then(|| self.ru.get(&format!("good:{id}")).cloned())
            .flatten()
            .unwrap_or_else(|| id.replace('_', " "))
    }

    /// A scene anchor by id, or by its English name when there is no Russian one.
    pub fn anchor(&self, id: &str, name: &str) -> String {
        self.ru()
            .then(|| self.ru.get(&format!("anchor:{id}")).cloned())
            .flatten()
            .unwrap_or_else(|| name.into())
    }

    /// A spell, item, feature, resource or effect by id; `name` is the engine's English name. An
    /// item is called what `things/lines.json` calls it, in both languages (CON-116).
    pub fn thing(&self, id: &str, name: &str) -> String {
        self.ru()
            .then(|| {
                let things = &ru_dictionary().things;
                let feature = || feature_ru(id)?.name.as_ref();
                // A beast's form is called as the beast is.
                let feat = || things.get(&feat_choice(id));
                things.get(id).or_else(feature).or_else(feat).cloned()
            })
            .flatten()
            .or_else(|| crate::things::name_of(id, self.language))
            .or_else(|| {
                self.ru()
                    .then(|| crate::beasts::blow_ru(id))
                    .flatten()
                    .map(|b| b.0)
            })
            .unwrap_or_else(|| name.into())
    }

    /// An effect by its wire id: by its own words, or as the spell (`spell/bane`), the Help or the
    /// feature (`cleric/turned`) that laid it is called.
    pub fn effect(&self, id: &str, name: &str) -> String {
        let things = &ru_dictionary().things;
        let mut parts = id.split('/');
        let of = match (parts.next(), parts.next()) {
            (Some("spell"), Some(spell)) => spell.to_owned(),
            (Some("help"), _) => "help".to_owned(),
            _ => id.replace('/', "."),
        };
        match things.get(id).or_else(|| things.get(&of)) {
            Some(word) if self.ru() => word.clone(),
            _ => self.thing(id, name),
        }
    }

    /// A weapon the engine names in an option (`Light Crossbow`), in small letters.
    fn weapon(&self, english: &str) -> String {
        let id = english.to_lowercase().replace(' ', "_");
        crate::things::name_of(&id, self.language)
            .map_or_else(|| english.into(), |name| name.to_lowercase())
    }

    /// An option by id; `name` is the engine's English name. A spell with no entry of its own is
    /// called what the level-up page calls it, with the weapon it is cast with, if the engine
    /// names one (`True Strike (Longsword)`).
    pub fn option(&self, id: &str, name: &str) -> String {
        if self.ru() {
            by_option(&ru_dictionary().options, id)
                .cloned()
                .or_else(|| weapon_attack_ru(id))
                .or_else(|| {
                    let spell = ru_dictionary().things.get(spell_of(id)?)?;
                    let weapon = name.strip_suffix(')').and_then(|n| n.split_once(" ("));
                    Some(match weapon {
                        Some((_, "Ritual")) => format!("{spell} (ритуал)"),
                        Some((_, weapon)) => format!("{spell} ({})", self.weapon(weapon)),
                        None => spell.clone(),
                    })
                })
                .unwrap_or_else(|| name.into())
        } else {
            match id {
                "druid/wild_shape" => "Beast shape".into(),
                "druid/leave_wild_shape" => "Return to your own shape".into(),
                _ => name.into(),
            }
        }
    }

    /// A variant of an option: a skill (`help/athletics`), a kind of
    /// damage (`chromatic_orb/cold`), or the dictionary's word.
    pub fn variant(&self, id: &str, name: &str) -> String {
        if !self.ru() {
            return name.into();
        }
        if let Some(word) = ru_dictionary().variants.get(id) {
            return word.clone();
        }
        if let Some(beast) = id.strip_prefix("wild_shape/") {
            return self.thing(beast, name).to_lowercase();
        }
        let last = serde_json::Value::from(id.rsplit('/').next().unwrap_or(id));
        if let Ok(damage) = serde_json::from_value::<DamageType>(last.clone()) {
            return damage_ru(damage).into();
        }
        serde_json::from_value::<Skill>(last)
            .map_or_else(|_| name.into(), |skill| skill_ru(skill).into())
    }

    /// What a level-up choice asks, by the engine's label; one with no Russian words is «выбор» at
    /// a Russian seat. A spell learned instead of another is asked by the name of the one given up
    /// (API-100), and so is a feat taken instead of another (ENG-97).
    pub fn level_up_label(&self, label: &str) -> String {
        if !self.ru() {
            return label.into();
        }
        if let Some(spell) = label.strip_prefix("What to learn instead of ") {
            let id = option_id(spell);
            return format!(
                "что выучить вместо заклинания «{}»",
                self.learned(&id, spell)
            );
        }
        if let Some(spell) = label.strip_prefix("What to have ready instead of ") {
            let id = option_id(spell);
            return format!(
                "что держать наготове вместо заклинания «{}»",
                self.learned(&id, spell)
            );
        }
        if let Some((id, feat)) = feat_to_change(label) {
            return format!("на что сменить «{}»", self.thing(&id, feat));
        }
        self.thing(label, "выбор")
    }

    /// The option that keeps a feat a level-up offers to change: `name` is the engine's "Keep
    /// Defense" (ENG-97).
    pub fn kept(&self, feat: &str, name: &str) -> String {
        if self.ru() {
            format!("Оставить «{}»", self.thing(feat, name))
        } else {
            name.into()
        }
    }

    /// The option that keeps what is ready in the morning (API-111): `name` is the engine's "Keep
    /// them all", "Keep the rest" or "Keep Shield".
    pub fn kept_ready(&self, name: &str) -> String {
        if !self.ru() {
            return name.into();
        }
        match name.strip_prefix("Keep ") {
            Some("the rest") => "Остальное не менять".into(),
            Some("them all") | None => self.thing("keep", name),
            Some(spell) => format!("Оставить «{}»", self.learned(&option_id(spell), spell)),
        }
    }

    /// What a level-up or a morning offers, by its option's id: never an item, so the spell Shield
    /// is not called as the shield is.
    pub fn learned(&self, id: &str, name: &str) -> String {
        let spell = ru_dictionary().things.get(&format!("spell/{id}"));
        match spell.filter(|_| self.ru()) {
            Some(spell) => spell.clone(),
            None => self.thing(id, name),
        }
    }

    /// The line under a level-up choice (AGT-146): the dictionary's at a Russian seat, which
    /// shows no English line.
    pub fn level_up_line(&self, id: &str, summary: Option<&str>) -> Option<String> {
        if self.ru() {
            let line = ru_dictionary().level_up.get(id)?;
            Some(match summary.and_then(score_ru) {
                Some(score) => format!("{line} {score}"),
                None => line.clone(),
            })
        } else {
            summary.map(String::from)
        }
    }

    /// What a spell on the sheet does: the engine's words, or at a Russian seat the level-up
    /// page's, which shows no English line.
    pub fn spell_line(&self, id: &str, summary: Option<&str>) -> Option<String> {
        if self.ru() {
            ru_dictionary().level_up.get(id).cloned()
        } else {
            summary.map(String::from)
        }
    }

    /// What a feature on the sheet does, as [`Self::spell_line`] tells a spell.
    pub fn feature_line(&self, id: &str, summary: Option<&str>) -> Option<String> {
        if self.ru() {
            let line = feature_ru(id).map(|f| &f.line);
            line.or_else(|| ru_dictionary().level_up.get(&feat_choice(id)))
                .cloned()
        } else {
            summary.map(String::from)
        }
    }

    /// An option's rule summary for the action card; a spell with none of its own reads its
    /// level-up line.
    pub fn summary(&self, id: &str, summary: Option<&str>) -> Option<String> {
        if self.ru() {
            if let Some(words) = summary.and_then(narrated_ru) {
                return Some(words.into());
            }
            by_option(&ru_dictionary().summaries, id)
                .or_else(|| ru_dictionary().summaries.get(id.rsplit_once('/')?.0))
                .or_else(|| ru_dictionary().level_up.get(spell_of(id)?))
                .cloned()
                .or_else(|| summary.map(String::from))
        } else {
            summary.map(String::from)
        }
    }
}

/// The feat a level-up offers to change, by the choice's label: its option id and its name. The line
/// that keeps it tells what it does (ENG-97).
pub fn feat_to_change(label: &str) -> Option<(String, &str)> {
    let feat = label.strip_prefix("What to take instead of ")?;
    Some((option_id(feat), feat))
}

/// Whether a level-up choice asks which of the hero's feats to give up, by its label (ENG-97).
pub fn gives_up(label: &str) -> bool {
    label.ends_with(": one of yours to give up for another")
}

/// The id of an option by its English name: "Devil's Sight" is `devils_sight`, "Agonizing Blast
/// (Chill Touch)" is `agonizing_blast_chill_touch`.
fn option_id(name: &str) -> String {
    let kept = |c: &char| c.is_ascii_alphanumeric() || *c == ' ';
    let plain: String = name.chars().filter(kept).collect();
    plain.to_lowercase().replace(' ', "_")
}

/// An ability's point at a level-up in Russian, without what the ability is for: the engine's
/// "Health and stamina. 17 now, 18 after: +4 to its rolls, up from +3." or "... 16 now, 17 after:
/// its rolls stay at +3 until 18." Any other line is no score's.
fn score_ru(summary: &str) -> Option<String> {
    let (_, score) = summary.split_once(". ")?;
    let (now, rest) = score.split_once(" now, ")?;
    let (after, rolls) = rest.split_once(" after: ")?;
    let rolls = rolls.strip_suffix('.')?;
    let rolls = if let Some(stay) = rolls.strip_prefix("its rolls stay at ") {
        let (bonus, next) = stay.split_once(" until ")?;
        format!("к броскам по-прежнему {bonus}, пока не дойдёт до {next}")
    } else {
        let (bonus, was) = rolls.split_once(" to its rolls, up from ")?;
        format!("к броскам {bonus} вместо {was}")
    };
    Some(format!("Сейчас {now}, станет {after}: {rolls}."))
}

/// Where a line goes: the seat's story, or `/log`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatSite {
    /// The story.
    Seat,
    /// `/log`.
    Log,
}

/// What a line is written with.
#[derive(Debug, Clone, Copy)]
pub struct SeatContext<'a> {
    /// The run's names.
    pub names: &'a SeatNames,
    /// The human's character, for their own coin and experience lines (B4).
    pub human: Option<&'a str>,
    /// Where the line goes.
    pub site: SeatSite,
    /// The whole party, so a rest everyone took names the party, not each of them.
    pub party: Option<&'a [Handle]>,
    /// The card the event belongs to, for advice, votes and outcomes.
    pub card: Option<&'a CardOnSeat>,
}

/// The line the seat shows for `event`, or none to show nothing.
pub fn seat_line(event: &Event, ctx: &SeatContext) -> Option<String> {
    match ctx.names.language {
        _ if ctx.site != SeatSite::Log && is_of_a_hold(&event.kind) => None,
        _ if ctx.site != SeatSite::Log && is_of_a_shape(&event.kind) => None,
        Language::En => en_line(event, ctx),
        Language::Ru => ru_line(event, ctx),
    }
}

/// The roll id a line carries, which the seat writes last and dim (Rule 4).
pub fn roll_of(event: &Event) -> Option<&str> {
    match &event.kind {
        EventKind::Roll { roll } => Some(Roll::of(roll).id),
        _ => None,
    }
}

/// The engine's line, with a roll's id first (TS `eventLine`).
pub fn event_line(event: &Event) -> String {
    match roll_of(event) {
        Some(id) => format!("[{id}] {}", event.text),
        None => event.text.clone(),
    }
}

/// The engine's line as the Narrator reads it: under an action whose effect the engine does not
/// resolve, what those words say happens (contract `action.narrated`).
pub fn told_line(event: &Event) -> String {
    let line = event_line(event);
    match &event.kind {
        EventKind::Action {
            narrated: Some(words),
            ..
        } => format!("{line}\n  narrated: {words}"),
        _ => line,
    }
}

/// The words of an action the engine does not resolve, for a seat whose Narrator did not tell it:
/// the rule's own, quoted, since they speak to whoever acts. `None` for any other event, and at a
/// Russian seat whose dictionary lacks them.
pub fn narrated_words(event: &Event, names: &SeatNames) -> Option<String> {
    let EventKind::Action {
        option_id,
        name,
        narrated: Some(words),
        ..
    } = &event.kind
    else {
        return None;
    };
    if !names.ru() {
        return Some(format!("The rule says: \u{201c}{words}\u{201d}"));
    }
    let words = narrated_ru(words)
        .map(String::from)
        .or_else(|| {
            let id = variant_told(&option_id.0, name)?;
            ru_dictionary().summaries.get(&id).cloned()
        })
        .or_else(|| names.summary(&option_id.0, None))?;
    Some(format!("Правило говорит: «{words}»"))
}

/// The variant a cast's name carries ("Thaumaturgy: Tremors"), by its wire id
/// (`thaumaturgy/tremors`).
fn variant_told(option_id: &str, name: &str) -> Option<String> {
    let (_, variant) = name.split_once(": ")?;
    let variant = variant.to_lowercase().replace(' ', "_");
    Some(format!("{}/{variant}", spell_of(option_id)?))
}

/// What a roll shows the seat, from either view.
pub(crate) struct Roll<'a> {
    pub(crate) id: &'a str,
    pub(crate) kind: RollKind,
    pub(crate) label: &'a str,
    pub(crate) roller: &'a str,
    pub(crate) target: Option<&'a str>,
    pub(crate) dice: &'a [DiceRolled],
    pub(crate) total: i32,
    pub(crate) outcome: RollOutcome,
}

impl<'a> Roll<'a> {
    pub(crate) fn of(roll: &'a RollView) -> Self {
        match roll {
            RollView::Full {
                id,
                kind,
                label,
                roller,
                target,
                dice,
                total,
                outcome,
                ..
            }
            | RollView::Player {
                id,
                kind,
                label,
                roller,
                target,
                dice,
                total,
                outcome,
                ..
            } => Roll {
                id: id.0.as_str(),
                kind: *kind,
                label,
                roller: &roller.0,
                target: target.as_ref().map(|t| t.0.as_str()),
                dice,
                total: *total,
                outcome: *outcome,
            },
        }
    }
}

/// Copper as coins in words (TS `coinPhrase`): 200 is "2 gold pieces", 120 "1 gold piece and 2
/// silver pieces".
pub fn coin_phrase(copper: u32) -> String {
    let parts: Vec<String> = [
        (copper / 100, "gold"),
        (copper % 100 / 10, "silver"),
        (copper % 10, "copper"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, metal)| format!("{n} {metal} piece{}", if n == 1 { "" } else { "s" }))
    .collect();
    joined_en(&parts).unwrap_or_else(|| "nothing".into())
}

/// A purse's own coins in English, by denomination, none for an empty one: "1 platinum piece and
/// 3 gold pieces".
fn purse_en(coins: &Coins) -> Option<String> {
    let parts: Vec<String> = [
        (coins.pp, "platinum"),
        (coins.gp, "gold"),
        (coins.ep, "electrum"),
        (coins.sp, "silver"),
        (coins.cp, "copper"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, metal)| format!("{n} {metal} piece{}", if n == 1 { "" } else { "s" }))
    .collect();
    joined_en(&parts)
}

/// "a", "a and b", "a, b and c"; none for nothing.
fn joined_en(parts: &[String]) -> Option<String> {
    match parts {
        [] => None,
        [one] => Some(one.clone()),
        [head @ .., last] => Some(format!("{} and {last}", head.join(", "))),
    }
}

/// The items a search turned up, by their names at the seat, each with how many there are.
fn found_things(items: &[CarriedItem], names: &SeatNames) -> Vec<String> {
    items
        .iter()
        .map(|line| {
            let thing = names.thing(&line.item, &titled(&line.item));
            if line.quantity > 1 {
                format!("{thing} ×{}", line.quantity)
            } else {
                thing
            }
        })
        .collect()
}

/// Why the experience is what it is, after its line: the foes that got away bring half, and one
/// that did not get away again brings the rest (rules X1 and X3). Empty when all paid in full.
fn paid_en(half_for: &[Handle], rest_for: &[Handle], names: &SeatNames) -> String {
    let who = |foes: &[Handle]| {
        let named: Vec<String> = foes.iter().map(|h| names.who(&h.0)).collect();
        joined_en(&named).map(|all| raised(&all))
    };
    let mut said = String::new();
    if let Some(alive) = who(half_for) {
        said += &match half_for {
            [_] => format!(" {alive} is still alive, so that is only half of what it was worth."),
            _ => format!(" {alive} are still alive, so they bring only half of theirs."),
        };
    }
    if let Some(caught) = who(rest_for) {
        said += &format!(" {caught} did not get away this time.");
    }
    said
}

/// The same in Russian. The names stand after a colon: the seat has only their nominative, and
/// the words before it fit one foe and many.
fn paid_ru(half_for: &[Handle], rest_for: &[Handle], names: &SeatNames) -> String {
    let who = |foes: &[Handle]| -> String {
        let named: Vec<String> = foes.iter().map(|h| names.who(&h.0)).collect();
        named.join(", ")
    };
    let mut said = String::new();
    if !half_for.is_empty() {
        said += &format!(" За тех, кто уцелел, только половина: {}.", who(half_for));
    }
    if !rest_for.is_empty() {
        said += &format!(" А эти на сей раз не ушли: {}.", who(rest_for));
    }
    said
}

/// What an engine event did for the human's own character, as one plain line the human sees at
/// once (TS `yourLine`; B4, decision 0058): coin paid to them or by them, and experience gained;
/// the other holder named as the seat names it (`goblin 7`, not the handle).
pub fn your_line(event: &Event, human: &str, names: &SeatNames) -> Option<String> {
    // At a sentence's start the name is raised; mid-sentence it stays as the seat says it.
    let known = |holder: &str| !holder.is_empty() && !holder.contains(':');
    let named = |holder: &str| known(holder).then(|| names.person(holder));
    let mid = |holder: &str| known(holder).then(|| names.who(holder));
    match &event.kind {
        EventKind::XpAwarded {
            actor,
            xp,
            total,
            can_level_up,
            half_for,
            rest_for,
            ..
        } if actor.0 == human => Some(format!(
            "You gain {xp} experience, {total} in all{}.{}",
            if *can_level_up {
                ": enough for your next level"
            } else {
                ""
            },
            paid_en(half_for, rest_for, names)
        )),
        // A thing taken off the ground or a post into the human's pack: the same found line.
        EventKind::ItemPickedUp { actor, item, .. } if actor.0 == human => Some(format!(
            "New in your pack: {}.",
            names.thing(item, &titled(item))
        )),
        // A thing looted into the human's pack: the quiet found line (CON-58).
        EventKind::Ledger {
            to,
            what: LedgerGoods::Item { item, quantity },
            reason: LedgerReason::Loot,
            ..
        } if to == human => {
            let more = if *quantity > 1 {
                format!(" ×{quantity}")
            } else {
                String::new()
            };
            Some(format!(
                "New in your pack: {}{more}.",
                names.thing(item, &titled(item))
            ))
        }
        EventKind::Ledger {
            from,
            to,
            what: LedgerGoods::Coins { copper },
            reason,
            ..
        } => {
            let coins = coin_phrase(*copper);
            if to == human {
                return Some(match reason {
                    LedgerReason::Wage => format!("You are paid your wages: {coins}."),
                    LedgerReason::Loot | LedgerReason::Theft => format!("You take {coins}."),
                    LedgerReason::Reward => format!("You are given {coins} as a reward."),
                    _ => named(from).map_or_else(
                        || format!("You receive {coins}."),
                        |f| format!("{f} gives you {coins}."),
                    ),
                });
            }
            if from == human {
                return Some(match reason {
                    LedgerReason::Inn => format!("You pay {coins} for the inn."),
                    LedgerReason::Toll => format!("You pay {coins}."),
                    LedgerReason::Loot | LedgerReason::Theft => named(to).map_or_else(
                        || format!("You lose {coins}."),
                        |t| format!("{t} takes {coins} of yours."),
                    ),
                    _ => mid(to).map_or_else(
                        || format!("You pay {coins}."),
                        |t| format!("You give {coins} to {t}."),
                    ),
                });
            }
            None
        }
        _ => None,
    }
}

fn everyone(participants: &[Handle], ctx: &SeatContext) -> bool {
    ctx.party
        .is_some_and(|party| party.len() > 1 && party.iter().all(|h| participants.contains(h)))
}

/// Card words in the seat's quotes, unless the own move is already quoted.
fn quoted(text: &str) -> String {
    if text.starts_with('«') {
        text.into()
    } else {
        format!("«{text}»")
    }
}

/// A choice's words on the card it belongs to; an own move reads as the player's words.
fn choice_words(choice: &str, card: Option<&CardOnSeat>, ru: bool) -> String {
    if choice == "own_move"
        && let Some(own) = card
            .and_then(|c| c.own_move.as_deref())
            .filter(|o| !o.is_empty())
    {
        return if ru {
            format!("«{own}»")
        } else {
            format!("\"{own}\"")
        };
    }
    // The line ends the sentence itself: "Pay him and cross." reads "advises: Pay him and cross."
    let words = card
        .and_then(|c| c.choices.get(choice))
        .map_or(choice, String::as_str);
    words.strip_suffix(['.', '!']).unwrap_or(words).into()
}

/// The d20 a check or an attack kept, and the other one under Advantage or Disadvantage.
fn d20(roll: &Roll) -> Option<(i64, Option<i64>)> {
    let die = roll.dice.iter().find(|d| d.dice.ends_with("d20"))?;
    let kept = i64::from(die.kept);
    let results: Vec<i64> = die.results.iter().map(|r| i64::from(*r)).collect();
    let first_kept = results.iter().position(|r| *r == kept);
    let other = if results.len() > 1 {
        results
            .iter()
            .enumerate()
            .find(|(i, r)| **r != kept || first_kept != Some(*i))
            .map(|(_, r)| *r)
    } else {
        None
    };
    Some((kept, other))
}

const ABILITIES: [Ability; 6] = [
    Ability::Strength,
    Ability::Dexterity,
    Ability::Constitution,
    Ability::Intelligence,
    Ability::Wisdom,
    Ability::Charisma,
];

fn id_of<T: serde::Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(id)) => id,
        _ => String::new(),
    }
}

/// The skill and the ability a roll's label names: "a Strength (Athletics) check".
fn labelled(label: &str) -> (Option<Skill>, Option<Ability>) {
    // `/\(([^)]+)\)/`: the first `(` with something before its `)`.
    let inner = label.match_indices('(').find_map(|(open, _)| {
        let rest = &label[open + 1..];
        let close = rest.find(')')?;
        (close > 0).then(|| &rest[..close])
    });
    let skill = inner.and_then(|title| {
        let id = title
            .split(' ')
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
            .join("_");
        serde_json::from_value::<Skill>(serde_json::Value::String(id))
            .ok()
            .filter(|s| titled(&id_of(*s)) == title)
    });
    let ability = ABILITIES
        .into_iter()
        .find(|a| label.contains(&titled(&id_of(*a))));
    (skill, ability)
}

/// A check, outcome first (design §4): "Bren, Athletics: it worked. The die shows 10, 13 with
/// the skill." No target number; the seat adds the roll id last.
fn check_en(roll: &Roll, n: &SeatNames) -> String {
    let (skill, ability) = labelled(roll.label);
    let what = skill
        .map(|s| titled(&id_of(s)))
        .or_else(|| ability.map(|a| titled(&id_of(a))))
        .unwrap_or_else(|| roll.label.into());
    let outcome = if roll.outcome == RollOutcome::Success {
        "it worked"
    } else {
        "it didn't work"
    };
    let dice = match d20(roll) {
        Some((kept, other)) => format!(
            " The die shows {kept}{}, {} with the {}.",
            other.map_or_else(String::new, |o| format!(" (of two: {kept} and {o})")),
            roll.total,
            if skill.is_some() { "skill" } else { "ability" }
        ),
        None => format!(" {} in all.", roll.total),
    };
    format!("{}, {what}: {outcome}.{dice}", n.person(roll.roller))
}

/// The thing a `last_charge` roll is for, by its label ("the last charge of Wand of Magic
/// Missiles"), in the seat's words.
fn last_charge_of(roll: &Roll, n: &SeatNames) -> String {
    let name = roll
        .label
        .strip_prefix("the last charge of ")
        .unwrap_or(roll.label);
    n.thing(&name.to_lowercase().replace([' ', '-'], "_"), name)
}

/// "serve" for boots and gloves, "serves" for a cloak.
fn serve_en(thing: &str) -> &'static str {
    if thing.split(' ').next().is_some_and(|w| w.ends_with('s')) {
        "serve"
    } else {
        "serves"
    }
}

/// Whether a Russian thing's name is in the plural (перчатки, сапоги).
fn many_ru(thing: &str) -> bool {
    thing
        .split(' ')
        .next()
        .is_some_and(|w| w.ends_with(['и', 'ы']))
}

/// The seat's own player as `you`, anyone else by name.
fn you_or_name(ctx: &SeatContext, actor: &Handle) -> String {
    if ctx.human == Some(actor.0.as_str()) {
        "you".into()
    } else {
        ctx.names.person(&actor.0)
    }
}

/// What a weapon's own way, fire or an injury did to a creature, in plain words, and how it ended: spent on a
/// roll or simply over (CON-112). `None`: another effect, told by its name.
fn mastery_line(event: &Event, ctx: &SeatContext) -> Option<String> {
    match &event.kind {
        EventKind::EffectStarted {
            target,
            effect,
            source,
            ..
        } => mastery_laid(effect, target, source, ctx),
        EventKind::EffectEnded {
            target,
            effect,
            roll,
            ..
        } => mastery_over(effect, target, roll.is_some(), ctx),
        _ => None,
    }
}

fn mastery_laid(effect: &str, on: &Handle, by: &Handle, ctx: &SeatContext) -> Option<String> {
    let who = ctx.names.person(&on.0);
    let yours = ctx.human == Some(by.0.as_str());
    let striker = ctx.names.person(&by.0);
    Some(match (effect, ctx.names.ru()) {
        ("burning", true) => format!("{who} горит."),
        ("burning", false) => format!("{who} is on fire."),
        ("injury/broken_leg", true) => format!("{who}: нога сломана."),
        ("injury/broken_leg", false) => format!("{who} has a broken leg."),
        ("injury/sick", true) => format!("{who}: болезнь."),
        ("injury/sick", false) => format!("{who} is ill."),
        ("mastery/sap", true) => format!("{who} теряет равновесие и в следующий раз бьёт неточно."),
        ("mastery/sap", false) => {
            format!("{who} is knocked off balance and likelier to miss with the next attack.")
        }
        ("mastery/slow", true) => {
            format!("{who} хромает и пробегает за ход на десять футов меньше.")
        }
        ("mastery/slow", false) => format!("{who} limps and covers ten feet less in a turn."),
        ("mastery/vex", true) if yours => {
            format!("{who} на миг раскрывается: твой следующий удар точнее.")
        }
        ("mastery/vex", true) => {
            format!("{who} на миг раскрывается: {striker} в следующий раз бьёт точнее.")
        }
        ("mastery/vex", false) if yours => {
            format!("{who} is caught off guard: your next attack is likelier to land.")
        }
        ("mastery/vex", false) => {
            format!("{who} is caught off guard: {striker}'s next attack is likelier to land.")
        }
        _ => return None,
    })
}

fn mastery_over(effect: &str, on: &Handle, spent: bool, ctx: &SeatContext) -> Option<String> {
    let who = ctx.names.person(&on.0);
    Some(match (effect, ctx.names.ru(), spent) {
        ("burning", true, _) => format!("{who} больше не горит."),
        ("burning", false, _) => format!("{who} is no longer on fire."),
        ("injury/broken_leg", true, _) => format!("{who}: нога срослась."),
        ("injury/broken_leg", false, _) => format!("{who}'s broken leg is whole again."),
        ("injury/sick", true, _) => format!("{who}: болезнь прошла."),
        ("injury/sick", false, _) => format!("{who} is well again."),
        ("mastery/sap", true, true) => format!("{who} бьёт, ещё не поймав равновесие."),
        ("mastery/sap", false, true) => format!("{who} was still off balance for that strike."),
        ("mastery/sap", true, false) => format!("{who} снова держит равновесие."),
        ("mastery/sap", false, false) => format!("{who} is steady again."),
        ("mastery/slow", true, _) => format!("{who} снова движется как прежде."),
        ("mastery/slow", false, _) => format!("{who} moves as fast as before."),
        ("mastery/vex", true, true) => "Этот удар шёл туда, где нет защиты.".into(),
        ("mastery/vex", false, true) => format!("{who} was still off guard for that strike."),
        ("mastery/vex", true, false) => format!("{who} снова настороже."),
        ("mastery/vex", false, false) => format!("{who} is on guard again."),
        _ => return None,
    })
}

fn en_line(event: &Event, ctx: &SeatContext) -> Option<String> {
    if let Some(mine) = ctx
        .human
        .filter(|h| !h.is_empty())
        .and_then(|human| your_line(event, human, ctx.names))
    {
        return Some(mine);
    }
    match &event.kind {
        // The Narrator's opening says where (design §4), and the loop's card panel shows the card's
        // words (AGT-114); `/log` keeps both lines.
        EventKind::SceneLoaded { .. } | EventKind::CardDrawn { .. } => {
            (ctx.site == SeatSite::Log).then(|| event_line(event))
        }
        EventKind::ItemPlaced { .. }
        | EventKind::ItemDropped { .. }
        | EventKind::ItemEquipped { .. }
        | EventKind::ItemUnequipped { .. }
        | EventKind::ItemUsed { .. }
        | EventKind::ItemDestroyed { .. }
        | EventKind::Searched { .. }
        | EventKind::LeftBehind { .. }
        | EventKind::ItemPickedUp { .. } => thing_en(event, ctx),
        EventKind::Attuned { .. } | EventKind::AttunementEnded { .. } => serves_en(event, ctx),
        // The map shows it and the Narrator tells it; `/log` keeps the line.
        EventKind::MarkLaid { .. } | EventKind::MarkNoticed { .. } | EventKind::MarkGone { .. } => {
            (ctx.site == SeatSite::Log).then(|| event_line(event))
        }
        EventKind::Roll { roll } => Some(roll_en(event, &Roll::of(roll), ctx)),
        EventKind::FormChanged { .. } if ctx.site == SeatSite::Seat => shape_line(event, ctx),
        EventKind::EffectStarted { .. } | EventKind::EffectEnded { .. }
            if ctx.site == SeatSite::Seat =>
        {
            mastery_line(event, ctx).or_else(|| Some(road_en(event, ctx)))
        }
        _ => Some(road_en(event, ctx)),
    }
}

/// The log's Russian line for a sound or a sight at a place of the scene (protocol §4.24).
fn mark_ru(kind: &EventKind, names: &SeatNames) -> Option<String> {
    match kind {
        EventKind::MarkLaid {
            name, mark_kind, ..
        } => {
            let sense = match mark_kind {
                MarkKind::Sound => "Слышно",
                MarkKind::Image => "Видно",
            };
            Some(format!("{sense}: {name}."))
        }
        EventKind::MarkNoticed { name, noticed, .. } if noticed.is_empty() => {
            Some(format!("Больше никто не замечает: {name}."))
        }
        EventKind::MarkNoticed { name, noticed, .. } => {
            Some(format!("Замечают ({name}): {}.", names.list(noticed)))
        }
        EventKind::MarkGone { name, .. } => Some(format!("Больше нет: {name}.")),
        _ => None,
    }
}

/// The engine's own line. `/log` keeps the roll id first, as it read before AGT-98; the seat writes
/// it last.
fn engine_line(event: &Event, ctx: &SeatContext) -> String {
    if ctx.site == SeatSite::Seat {
        ctx.names.named(&event.text)
    } else {
        event_line(event)
    }
}

/// What happened to a thing. `None`: the Narrator tells it.
fn thing_en(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let seat = ctx.site == SeatSite::Seat;
    let line = match &event.kind {
        // An item laid for the scene, dropped, put on or put away is the Narrator's to tell; `/log`
        // keeps the line, and the sheet shows what is worn.
        EventKind::ItemPlaced { .. }
        | EventKind::ItemDropped { .. }
        | EventKind::ItemEquipped { .. }
        | EventKind::ItemUnequipped { .. }
            if seat =>
        {
            return None;
        }
        EventKind::ItemPlaced { .. } | EventKind::ItemDropped { .. } => event_line(event),
        EventKind::ItemEquipped { actor, item } => format!(
            "{} {} the {}.",
            n.person(&actor.0),
            if in_hand(item) { "takes up" } else { "puts on" },
            n.thing(item, &titled(item)).to_lowercase()
        ),
        EventKind::ItemUnequipped { actor, item } => format!(
            "{} puts the {} away.",
            n.person(&actor.0),
            n.thing(item, &titled(item)).to_lowercase()
        ),
        // The engine's own line knows a potion and a torch; this one knows every thing's use.
        EventKind::ItemUsed {
            actor,
            item,
            target,
        } if seat => {
            let (by, thing) = used_thing(item, n);
            let who = n.person(&actor.0);
            let to_another = (target != actor).then(|| n.person(&target.0));
            match (by, to_another) {
                ("light", _) => format!("{who} lights the {thing}."),
                ("read", _) => format!("{who} reads the {thing}."),
                ("throw", _) => format!("{who} throws the {thing}."),
                ("coat", _) => format!("{who} coats a blade with the {thing}."),
                ("drink" | "eat", Some(to)) => format!("{who} gives {to} the {thing}."),
                ("drink", None) => format!("{who} drinks the {thing}."),
                ("eat", None) => format!("{who} eats the {thing}."),
                _ => format!("{who} uses the {thing}."),
            }
        }
        // The last charge's own line says that the thing crumbled, and a thing its owner breaks is
        // the Narrator's to tell (Vera on API-94: a second line only repeats it).
        EventKind::ItemDestroyed { .. } if seat => return None,
        EventKind::Searched {
            actor,
            from,
            coins,
            items,
        } => {
            let who = format!("{} searches {}", n.person(&actor.0), n.who(&from.0));
            let mut found = Vec::new();
            if let Some(purse) = purse_en(coins) {
                found.push(format!("a purse with {purse} in it"));
            }
            found.extend(found_things(items, n));
            if found.is_empty() {
                format!("{who} and finds nothing worth taking.")
            } else {
                format!("{who}: {}.", found.join(", "))
            }
        }
        EventKind::LeftBehind { handle, how, .. } => {
            let who = n.person(&handle.0);
            match how {
                LeftHow::Bound => format!("{who} is left behind, tied up."),
                LeftHow::Unbound => format!("{who} is left behind, and nobody tied those hands."),
                LeftHow::Released => format!("{who} is free to go, and already running."),
            }
        }
        EventKind::ItemPickedUp { actor, item, .. } if seat => format!(
            "{} takes the {}.",
            n.person(&actor.0),
            n.thing(item, &titled(item)).to_lowercase()
        ),
        _ => engine_line(event, ctx),
    };
    Some(line)
}

/// A thing that needs attunement (API-94): "it serves you" is the word the screens use, not the
/// rule's name. Only its owner's own screen and the Narrator's log see these two.
fn serves_en(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let line = match &event.kind {
        EventKind::Attuned { actor, item } => {
            let thing = n.thing(item, &titled(item)).to_lowercase();
            format!(
                "The {thing} now {} {}, at full power.",
                serve_en(&thing),
                you_or_name(ctx, actor)
            )
        }
        EventKind::AttunementEnded {
            actor,
            item,
            reason,
        } => {
            let thing = n.thing(item, &titled(item)).to_lowercase();
            let who = you_or_name(ctx, actor);
            if *reason == AttunementEnd::Choice {
                format!(
                    "The {thing} no longer {} {who}, but {who} still {} it.",
                    serve_en(&thing),
                    if who == "you" { "have" } else { "has" }
                )
            } else {
                format!("The {thing} no longer {} {who}.", serve_en(&thing))
            }
        }
        _ => return None,
    };
    Some(line)
}

/// A roll: a check, a last charge and a hit on an image in the seat's own words, the rest in the engine's.
fn roll_en(event: &Event, roll: &Roll, ctx: &SeatContext) -> String {
    if ctx.site != SeatSite::Seat {
        return engine_line(event, ctx);
    }
    match roll.kind {
        RollKind::SkillCheck | RollKind::AbilityCheck => check_en(roll, ctx.names),
        RollKind::LastCharge => {
            let thing = last_charge_of(roll, ctx.names).to_lowercase();
            if roll.outcome == RollOutcome::Success {
                format!(
                    "The last charge is spent, but the {thing} doesn't crumble. The die shows {}.",
                    roll.total
                )
            } else {
                format!(
                    "The last charge is spent, and the {thing} crumbles to dust. The die shows {}.",
                    roll.total
                )
            }
        }
        RollKind::MirrorImage => {
            let who = ctx.names.person(roll.roller);
            let total = roll.total;
            if roll.outcome == RollOutcome::Success {
                format!(
                    "But it was only an image of {who}, and it vanishes. Its die shows {total}, enough to draw the blow."
                )
            } else if image_dice(roll) > 1 {
                format!(
                    "The images fool nobody this time: their best die shows {total}, too low to draw the blow."
                )
            } else {
                format!(
                    "The last image fools nobody this time: its die shows {total}, too low to draw the blow."
                )
            }
        }
        _ => engine_line(event, ctx),
    }
}

/// How many dice a `mirror_image` roll has: one for each image that stood.
fn image_dice(roll: &Roll) -> usize {
    roll.dice.iter().map(|d| d.results.len()).sum()
}

/// The road's pay, rest and cards, in the seat's words; anything else in the engine's.
fn road_en(event: &Event, ctx: &SeatContext) -> String {
    let n = ctx.names;
    match (&event.kind, ctx.card) {
        // The payer is left unsaid: a dead merchant's purse pays too (ENG-49, rule M4).
        (
            EventKind::Ledger {
                to,
                what: LedgerGoods::Coins { copper },
                reason: LedgerReason::Wage,
                ..
            },
            _,
        ) => format!(
            "{} is paid {} in wages.",
            n.person(to),
            coin_phrase(*copper)
        ),
        // Every card payment reaches the wire as a toll: the seat does not name it (AGT-114).
        (
            EventKind::Ledger {
                from,
                what,
                reason: LedgerReason::Toll,
                ..
            },
            _,
        ) => match what {
            LedgerGoods::Coins { copper } => {
                format!("{} pays {}.", n.person(from), coin_phrase(*copper))
            }
            LedgerGoods::Item { .. } => match event.text.strip_suffix(" in toll.") {
                Some(head) => format!("{head}."),
                None => event.text.clone(),
            },
        },
        (
            EventKind::Rest {
                participants,
                rest: RestKind::Long,
            },
            _,
        ) => {
            let all = everyone(participants, ctx);
            let who = if all {
                "The party".to_string()
            } else {
                participants
                    .iter()
                    .map(|h| n.person(&h.0))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let s = if all || participants.len() > 1 {
                ""
            } else {
                "s"
            };
            format!("{who} rest{s} through the night until morning.")
        }
        (EventKind::CardAdvice { actor, choice }, Some(card)) => {
            let verb = if card.target == CardTarget::Blades {
                "votes"
            } else {
                "advises"
            };
            format!(
                "{} {verb}: {}.",
                n.person(&actor.0),
                choice_words(choice, Some(card), false)
            )
        }
        (EventKind::CardResolved { choice, .. }, Some(card)) => format!(
            "The card is decided: {}.",
            choice_words(choice, Some(card), false)
        ),
        (EventKind::TimeLost { minutes }, _) => {
            format!("The party loses {}.", duration_en(*minutes))
        }
        _ => engine_line(event, ctx),
    }
}

/// Whether the event tells of a hold on a creature (protocol §4.22). The seat's own lines for a
/// hero are `hold_lines`; the log keeps every one.
fn is_of_a_hold(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::TurnDriven { .. }
            | EventKind::EffectStarted {
                compelled: Some(_),
                ..
            }
            | EventKind::EffectEnded {
                reason: Some(_),
                ..
            }
    )
}

/// Whether the event is the option that takes or leaves a Beast's shape: `form_changed` tells it.
fn is_of_a_shape(kind: &EventKind) -> bool {
    matches!(kind, EventKind::Action { option_id, .. }
        if matches!(option_id.0.as_str(), "druid/wild_shape" | "druid/leave_wild_shape"))
}

/// A Beast's shape taken or gone, in the seat's language.
fn shape_line(event: &Event, ctx: &SeatContext) -> Option<String> {
    let EventKind::FormChanged {
        actor,
        form,
        was,
        reason,
    } = &event.kind
    else {
        return None;
    };
    crate::beasts::line(
        &ctx.names.person(&actor.0),
        form.as_ref(),
        was.as_ref(),
        *reason,
        ctx.names.language,
    )
}

/// An event's line in Russian; `None` when the seat is told nothing, or the Narrator tells it.
fn ru_line(event: &Event, ctx: &SeatContext) -> Option<String> {
    use EventKind as K;
    match &event.kind {
        K::SessionStarted { .. } => None,
        // The Narrator's opening says where (design §4); `/log` keeps that a scene began.
        K::SceneLoaded { .. } => (ctx.site == SeatSite::Log).then(|| "Новая сцена.".into()),
        // The Narrator's own lines never reach a seat; a view that sends one shows nothing.
        K::CheckResolved { .. }
        | K::FlagSet { .. }
        | K::HazardTriggered { .. }
        | K::ConditionImmune { .. }
        | K::Spawned { .. }
        | K::CreaturePlaced { .. }
        | K::SceneStands { .. }
        | K::CardsOffered { .. }
        | K::CardPicked { .. }
        | K::CardShown { .. }
        | K::DeedRemembered { .. }
        | K::SceneEnded { .. }
        | K::OwnMoveSet { .. }
        | K::NpcNamed { .. } => None,
        // What is heard or seen somewhere, and who heeds it: the map shows it, the Narrator tells
        // it; `/log` keeps the line.
        K::MarkLaid { .. } | K::MarkNoticed { .. } | K::MarkGone { .. } => (ctx.site
            == SeatSite::Log)
            .then(|| mark_ru(&event.kind, ctx.names))
            .flatten(),
        K::CombatStarted { .. }
        | K::Surrendered { .. }
        | K::TurnedHostile { .. }
        | K::Fled { .. }
        | K::CombatOver { .. }
        | K::Round { .. }
        | K::TurnStart { .. }
        | K::TurnEnd { .. }
        | K::Action { .. }
        | K::ActionDropped { .. }
        | K::Moved { .. } => fight_ru(event, ctx),
        K::Roll { roll } => Some(roll_ru(&Roll::of(roll), ctx.names, ctx.human)),
        K::DamageTaken { .. }
        | K::Healed { .. }
        | K::HitPoints { .. }
        | K::ConditionAdded { .. }
        | K::ConditionRemoved { .. }
        | K::ConcentrationStarted { .. }
        | K::ConcentrationEnded { .. }
        | K::LifeState { .. }
        | K::XpAwarded { .. }
        | K::LeveledUp { .. }
        | K::SpellsPrepared { .. } => body_ru(event, ctx),
        K::EffectStarted { .. } | K::EffectEnded { .. } => {
            mastery_line(event, ctx).or_else(|| body_ru(event, ctx))
        }
        K::FormChanged { .. } => shape_line(event, ctx),
        K::TurnDriven { actor, by, .. } => Some(format!(
            "{}: этот ход не свой, телом правит {}.",
            ctx.names.person(&actor.0),
            ctx.names.person(&by.0)
        )),
        K::ItemUsed { .. }
        | K::ItemDropped { .. }
        | K::ItemPlaced { .. }
        | K::ItemEquipped { .. }
        | K::ItemUnequipped { .. }
        | K::ItemDestroyed { .. }
        | K::Searched { .. }
        | K::LeftBehind { .. }
        | K::ItemPickedUp { .. }
        | K::Ledger { .. }
        | K::TheftNoticed { .. } => thing_ru(event, ctx),
        K::Attuned { .. } | K::AttunementEnded { .. } => serves_ru(event, ctx),
        K::CardDrawn { .. }
        | K::CardAdvice { .. }
        | K::CardResolved { .. }
        | K::CardOwnMove { .. }
        | K::OwnMoveRan { .. } => card_ru(event, ctx),
        K::Rest { .. }
        | K::Traveled { .. }
        | K::PlaceDiscovered { .. }
        | K::Night { .. }
        | K::CargoChanged { .. }
        | K::TimeLost { .. }
        | K::TimePassed { .. }
        | K::TripToStart { .. }
        | K::ScoutAhead { .. }
        | K::ScoutLooked { .. }
        | K::EscortSettled { .. } => road_ru(event, ctx),
    }
}

/// A fight's own events, and who moved where.
fn fight_ru(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let who = |h: &Handle| ctx.names.person(&h.0);
    let you = |h: &Handle| ctx.human == Some(h.0.as_str());
    let line = match &event.kind {
        EventKind::CombatStarted { participants } => {
            format!("Бой! Порядок ходов: {}.", n.list(participants))
        }
        EventKind::Surrendered { handles } => format!("Сдаются: {}.", n.list(handles)),
        EventKind::TurnedHostile { handles } => format!("Теперь враги: {}.", n.list(handles)),
        EventKind::Fled { handles } => format!("Бегут с поля боя: {}.", n.list(handles)),
        EventKind::CombatOver { winner, reason } => match (reason, winner) {
            (CombatOverReason::Surrender, _) => "Бой окончен: враг сдался.".into(),
            (CombatOverReason::Fled, _) => "Бой окончен: враг бежал.".into(),
            (CombatOverReason::Truce, _) => "Бой окончен: никто больше не нападает.".into(),
            (CombatOverReason::SideDown, Some(Side::Party)) => "Бой окончен: отряд победил.".into(),
            (CombatOverReason::SideDown, Some(Side::Hostile)) => {
                "Бой окончен: победа за врагом.".into()
            }
            _ => "Бой окончен.".into(),
        },
        EventKind::Round { number } => format!("Раунд {number}."),
        EventKind::TurnStart { actor } => {
            if you(actor) {
                "Твой ход.".into()
            } else {
                format!("Ходит {}.", n.who(&actor.0))
            }
        }
        EventKind::TurnEnd { actor } => {
            if you(actor) {
                "Твой ход окончен.".into()
            } else {
                format!("{} заканчивает ход.", who(actor))
            }
        }
        EventKind::Action {
            actor,
            option_id,
            name,
            targets,
            ..
        } => {
            let at_self = targets.len() == 1 && targets[0] == *actor;
            let target = if !targets.is_empty() && !at_self {
                format!(", цель: {}", n.list(targets))
            } else {
                String::new()
            };
            // Which word of Command, which wonder of Thaumaturgy.
            let variant = variant_told(&option_id.0, name)
                .and_then(|id| ru_dictionary().variants.get(&id))
                .map_or_else(String::new, |word| format!(", {}", lower(word)));
            format!(
                "{}: {}{variant}{target}.",
                who(actor),
                lower(&n.option(&option_id.0, name))
            )
        }
        EventKind::ActionDropped {
            actor,
            option_id,
            name,
            ..
        } => {
            format!(
                "{} идёт, но не успевает: {}.",
                who(actor),
                lower(&n.option(&option_id.0, name))
            )
        }
        EventKind::Moved {
            actor,
            pulled: Some(true),
            ..
        } => format!("{} скользит по земле, всё ближе к врагу.", who(actor)),
        EventKind::Moved {
            actor,
            forced: Some(true),
            ..
        } => format!("{} отлетает прочь.", who(actor)),
        EventKind::Moved { actor, anchor, .. } => match anchor.as_deref().filter(|a| !a.is_empty())
        {
            Some(anchor) => format!(
                "{} теперь здесь: {}.",
                who(actor),
                n.anchor(anchor, &anchor.replace('_', " "))
            ),
            None => format!("{} перемещается.", who(actor)),
        },
        _ => return None,
    };
    Some(line)
}

/// The Temporary Hit Points over a character's own.
fn over_ru(temp_hp: u32) -> String {
    if temp_hp > 0 {
        format!(", и ещё {temp_hp} сверху")
    } else {
        String::new()
    }
}

fn life_ru(who: &str, state: LifeState) -> String {
    match state {
        LifeState::Conscious => format!("{who} приходит в себя."),
        LifeState::Unconscious => format!("{who} падает без сознания."),
        LifeState::Stable => format!("{who}: кровь остановлена, смерть отступила."),
        LifeState::KnockedOut => format!("{who} падает без сознания, но дышит."),
        LifeState::Dead => format!("{who} гибнет."),
    }
}

/// What happened to a character: hurt, healed, under an effect, down, or grown a level.
fn body_ru(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let who = |h: &Handle| ctx.names.person(&h.0);
    let you = |h: &Handle| ctx.human == Some(h.0.as_str());
    let line = match &event.kind {
        EventKind::DamageTaken {
            target,
            amount,
            damage_type,
            parts,
            ..
        } => {
            let kinds = if parts.is_empty() {
                damage_ru(*damage_type).to_string()
            } else {
                let kind = |p: &DamagePart| format!("{} {}", damage_ru(p.damage_type), p.amount);
                parts.iter().map(kind).collect::<Vec<_>>().join(", ")
            };
            format!("{} получает урон: {amount} ({kinds}).", who(target))
        }
        EventKind::Healed { target, amount, .. } => format!("{}: здоровье +{amount}.", who(target)),
        EventKind::HitPoints {
            target,
            hp,
            hp_max,
            temp_hp,
        } => {
            let whose = if you(target) {
                "Твоё здоровье".to_string()
            } else {
                format!("{}, здоровье", who(target))
            };
            format!("{whose}: {hp} из {hp_max}{}.", over_ru(*temp_hp))
        }
        EventKind::ConditionAdded {
            target, condition, ..
        } => format!("{} {}.", who(target), condition_lines(*condition).0),
        EventKind::ConditionRemoved {
            target, condition, ..
        } => format!("{} {}.", who(target), condition_lines(*condition).1),
        EventKind::ConcentrationStarted { actor, spell } => {
            format!(
                "{} удерживает заклинание: {}.",
                who(actor),
                n.thing(spell, &titled(spell))
            )
        }
        EventKind::ConcentrationEnded {
            actor,
            spell,
            reason,
        } => format!(
            "{} больше не удерживает заклинание {}{}.",
            who(actor),
            n.thing(spell, &titled(spell)),
            concentration_ru(*reason)
        ),
        EventKind::EffectStarted {
            target,
            effect,
            name,
            ..
        } => {
            format!(
                "{}: действует {}.",
                who(target),
                lower(&n.effect(effect, name))
            )
        }
        EventKind::EffectEnded {
            target,
            effect,
            name,
            ..
        } => {
            format!(
                "{}: больше не действует {}.",
                who(target),
                lower(&n.effect(effect, name))
            )
        }
        EventKind::LifeState { target, state } => life_ru(&who(target), *state),
        EventKind::XpAwarded { .. } => xp_ru(&event.kind, ctx)?,
        EventKind::LeveledUp { actor, level } => {
            format!("{} достигает {level}-го уровня.", who(actor))
        }
        // Nobody but the hero's own player hears of it.
        EventKind::SpellsPrepared { .. } => "У тебя наготове другие заклинания.".into(),
        _ => return None,
    };
    Some(line)
}

/// Experience: to the human with what it is made of, to anyone else the bare number.
fn xp_ru(kind: &EventKind, ctx: &SeatContext) -> Option<String> {
    let EventKind::XpAwarded {
        actor,
        xp,
        total,
        can_level_up,
        half_for,
        rest_for,
        ..
    } = kind
    else {
        return None;
    };
    if ctx.human != Some(actor.0.as_str()) {
        return Some(format!(
            "{} получает {xp} опыта.",
            ctx.names.person(&actor.0)
        ));
    }
    let enough = if *can_level_up {
        ": хватает на следующий уровень"
    } else {
        ""
    };
    let paid = paid_ru(half_for, rest_for, ctx.names);
    Some(format!(
        "Ты получаешь {xp} опыта, всего {total}{enough}.{paid}"
    ))
}

/// A captive the party walks away from. No line knows whether `who` is he or she, so none says
/// "связанный".
fn left_ru(who: &str, how: LeftHow, with: Option<Bond>) -> String {
    match (how, with) {
        (LeftHow::Bound, Some(Bond::Manacles)) => {
            format!("{who} остаётся позади: кандалы держат.")
        }
        (LeftHow::Bound, _) => format!("{who} остаётся позади: верёвка держит."),
        (LeftHow::Unbound, _) => format!("{who} остаётся позади. Связывать не стали."),
        (LeftHow::Released, _) => format!("{who} может идти и уже бежит."),
    }
}

/// What happened to a thing or to coin.
fn thing_ru(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let who = |h: &Handle| ctx.names.person(&h.0);
    let you = |h: &Handle| ctx.human == Some(h.0.as_str());
    let line = match &event.kind {
        EventKind::ItemUsed {
            actor,
            item,
            target,
        } => {
            let (by, thing) = used_thing(item, n);
            let to_another = target != actor;
            match by {
                "light" => format!("{} зажигает {thing}.", who(actor)),
                "eat" if !to_another => format!("{} съедает {thing}.", who(actor)),
                "read" => format!("{} читает {thing}.", who(actor)),
                "throw" => format!("{} бросает {thing}.", who(actor)),
                "coat" => format!("{} берёт {thing} и смазывает оружие.", who(actor)),
                "drink" if !to_another => format!("{} выпивает {thing}.", who(actor)),
                "drink" | "eat" => {
                    let takes = if by == "eat" { "ест" } else { "пьёт" };
                    let to = n.who(&target.0);
                    format!("{} протягивает {thing}, и {to} {takes}.", who(actor))
                }
                _ => format!("{} пускает в ход {thing}.", who(actor)),
            }
        }
        // A drop and an item laid for the scene are the Narrator's to tell, as the throw in a
        // surrender is: a second line would say it twice (Vera on table #854). `/log` keeps them.
        EventKind::ItemDropped { actor, item, .. } => {
            return (ctx.site == SeatSite::Log).then(|| {
                format!(
                    "{} бросает наземь: {}.",
                    who(actor),
                    n.thing(item, &titled(item))
                )
            });
        }
        EventKind::ItemPlaced { .. } => return None,
        EventKind::ItemEquipped { actor, item } => {
            return (ctx.site == SeatSite::Log).then(|| {
                format!(
                    "{} {}: {}.",
                    who(actor),
                    if in_hand(item) {
                        "берёт в руки"
                    } else {
                        "надевает"
                    },
                    n.thing(item, &titled(item))
                )
            });
        }
        EventKind::ItemUnequipped { actor, item } => {
            return (ctx.site == SeatSite::Log)
                .then(|| format!("{} убирает: {}.", who(actor), n.thing(item, &titled(item))));
        }
        EventKind::ItemDestroyed { item, .. } => {
            return (ctx.site == SeatSite::Log)
                .then(|| format!("{}: этой вещи больше нет.", n.thing(item, &titled(item))));
        }
        // The seat has no name but the nominative, so the one searched stands after a colon.
        EventKind::Searched {
            actor,
            from,
            coins,
            items,
        } => {
            let purse = purse_ru(coins.pp, coins.gp, coins.ep, coins.sp, coins.cp);
            let mut found = Vec::new();
            if !purse.is_empty() {
                found.push(format!("кошель, а в нём {purse}"));
            }
            found.extend(found_things(items, n));
            let found = if found.is_empty() {
                "Ничего стоящего.".to_owned()
            } else {
                format!("Нашлось: {}.", found.join(", "))
            };
            format!("{} обыскивает: {}. {found}", who(actor), n.who(&from.0))
        }
        EventKind::LeftBehind { handle, how, bound } => {
            left_ru(&who(handle), *how, bound.as_ref().map(|b| b.with))
        }
        // Taken off the ground or off a post alike: the line names who has it now.
        EventKind::ItemPickedUp { actor, item, .. } if you(actor) => {
            format!("В мешке новое: {}.", n.thing(item, &titled(item)))
        }
        EventKind::ItemPickedUp { actor, item, .. } => {
            format!("{} забирает: {}.", who(actor), n.thing(item, &titled(item)))
        }
        EventKind::Ledger {
            from,
            to,
            what,
            reason,
            ..
        } => ledger_ru(from, to, what, *reason, n, ctx.human),
        EventKind::TheftNoticed { thief, target } => {
            format!("{} замечает кражу: это {}.", who(target), n.who(&thief.0))
        }
        _ => return None,
    };
    Some(line)
}

/// A thing that needs attunement begins or stops to serve its owner (API-94).
fn serves_ru(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let who = |h: &Handle| ctx.names.person(&h.0);
    let you = |h: &Handle| ctx.human == Some(h.0.as_str());
    let line = match &event.kind {
        EventKind::Attuned { actor, item } => {
            let thing = n.thing(item, &titled(item));
            let serves = if many_ru(&thing) {
                "служат"
            } else {
                "служит"
            };
            if you(actor) {
                format!("{thing} теперь {serves} тебе в полную силу.")
            } else {
                format!("{}: теперь {serves} {}.", who(actor), lower(&thing))
            }
        }
        EventKind::AttunementEnded {
            actor,
            item,
            reason,
        } => {
            let thing = n.thing(item, &titled(item));
            let (serves, stays) = if many_ru(&thing) {
                ("служат", "остаются")
            } else {
                ("служит", "остаётся")
            };
            match (you(actor), reason) {
                (true, AttunementEnd::Choice) => {
                    format!("{thing} больше не {serves} тебе, но {stays} у тебя.")
                }
                (true, _) => format!("{thing} больше не {serves} тебе."),
                (false, _) => format!("{}: больше не {serves} {}.", who(actor), lower(&thing)),
            }
        }
        _ => return None,
    };
    Some(line)
}

/// The road's cards and what was said on them.
fn card_ru(event: &Event, ctx: &SeatContext) -> Option<String> {
    let who = |h: &Handle| ctx.names.person(&h.0);
    let line = match &event.kind {
        // The loop's card panel shows the card's words; `/log` keeps this line (AGT-114).
        EventKind::CardDrawn { card_text, .. } => {
            if ctx.site == SeatSite::Seat {
                return None;
            }
            format!(
                "На дороге: {}",
                ctx.card.map_or(card_text.as_str(), |c| c.text.as_str())
            )
        }
        EventKind::CardAdvice { actor, choice } => {
            let verb = if ctx.card.is_some_and(|c| c.target == CardTarget::Blades) {
                "голосует"
            } else {
                "советует"
            };
            format!(
                "{} {verb}: {}.",
                who(actor),
                quoted(&choice_words(choice, ctx.card, true))
            )
        }
        EventKind::CardResolved { choice, .. } => {
            format!("Решено: {}.", quoted(&choice_words(choice, ctx.card, true)))
        }
        EventKind::CardOwnMove {
            actor,
            words,
            skill,
        } => {
            format!(
                "{} предлагает своё: «{words}» ({}).",
                who(actor),
                skill_ru(*skill)
            )
        }
        // A fall runs no choice: its line is the table's (AGT-112).
        EventKind::OwnMoveRan { choice, roll, .. } => {
            let choice = choice.as_deref()?;
            let words = choice_words(choice, ctx.card, false);
            if roll.as_ref().is_some_and(|r| !r.0.is_empty()) {
                format!("Своё дело ведёт к выбору: {words}.")
            } else {
                format!("Предложивший без сознания, и без броска выходит: {words}.")
            }
        }
        _ => return None,
    };
    Some(line)
}

/// The road: rests, travel, nights, cargo, time and the escort's pay.
fn road_ru(event: &Event, ctx: &SeatContext) -> Option<String> {
    let n = ctx.names;
    let who = |h: &Handle| ctx.names.person(&h.0);
    let line = match &event.kind {
        EventKind::Rest { participants, rest } => {
            let all = if everyone(participants, ctx) {
                "Отряд".to_string()
            } else {
                n.list(participants)
            };
            match rest {
                RestKind::Long => format!("{all}: отдых всю ночь, до утра."),
                RestKind::Short => format!("{all}: короткий привал."),
            }
        }
        EventKind::Traveled { leg } => {
            if leg.arrived {
                let at = match &leg.at {
                    WorldPosition::At { place } => format!(": {}", n.place(place, None)),
                    _ => String::new(),
                };
                format!("Обоз проходит {} и прибывает{at}.", miles_ru(leg.miles))
            } else {
                format!(
                    "Обоз проходит {}; на сегодня дорога кончена, ночь застанет в пути.",
                    miles_ru(leg.miles)
                )
            }
        }
        EventKind::PlaceDiscovered { place, .. } => {
            format!("Отряд находит новое место: {}.", n.place(place, None))
        }
        EventKind::Night { night } => night_ru(night, n),
        EventKind::CargoChanged { good, change } => {
            if *change >= 0 {
                format!("Обоз получает: {}, {change}.", n.good(good))
            } else {
                format!("Обоз теряет: {}, {}.", n.good(good), -i64::from(*change))
            }
        }
        EventKind::TimeLost { minutes } => format!("Отряд теряет {}.", duration_ru(*minutes, true)),
        EventKind::TimePassed { minutes, clock } => format!(
            "Проходит {}. День {}, {}.",
            duration_ru(*minutes, false),
            clock.day,
            watch_ru(clock.watch)
        ),
        EventKind::TripToStart { from, days } => {
            if *days == 0 {
                format!(
                    "Новый подряд начинается там, где кончился прошлый: {}.",
                    n.place(from, None)
                )
            } else {
                format!(
                    "Отряд идёт {} от места «{}» к началу нового подряда.",
                    plural(i64::from(*days), "день", "дня", "дней"),
                    n.place(from, None)
                )
            }
        }
        EventKind::ScoutAhead { actor } => {
            format!("{} идёт впереди обоза разведчиком.", who(actor))
        }
        EventKind::ScoutLooked { actor, saw, .. } => {
            if *saw {
                format!("{} замечает, что ждёт впереди.", who(actor))
            } else {
                format!("{} смотрит вперёд, но ничего не замечает.", who(actor))
            }
        }
        EventKind::EscortSettled { destination, purse } => {
            escort_ru(&n.place(destination, None), *purse)
        }
        _ => return None,
    };
    Some(line)
}

fn night_ru(night: &NightView, n: &SeatNames) -> String {
    let rested = if night.rested.is_empty() {
        " Никто не отдохнул.".to_string()
    } else {
        format!(" Отдохнули: {}.", n.list(&night.rested))
    };
    let not_rested = if !night.not_rested.is_empty() && !night.rested.is_empty() {
        format!(" Не отдохнули: {}.", n.list(&night.not_rested))
    } else {
        String::new()
    };
    let hungry = if night.hungry.is_empty() {
        String::new()
    } else {
        format!(" Голодны: {}.", n.list(&night.hungry))
    };
    let lodging = if night.lodging == Lodging::Inn {
        "на постоялом дворе"
    } else {
        "в лагере"
    };
    format!("Ночь {lodging}.{rested}{not_rested}{hungry}")
}

/// The escort's pay at `place`. A dead merchant pays nobody (ENG-49, rule M4).
fn escort_ru(place: &str, purse: ArrivalPurse) -> String {
    match purse {
        ArrivalPurse::Carried => {
            format!(
                "Обоз прибыл: {place}. Наёмникам отсчитали плату из кошеля, который отряд довёз."
            )
        }
        ArrivalPurse::Shared => {
            format!(
                "Обоз прибыл: {place}. Кошель торговца отряд уже поделил; платить больше нечем."
            )
        }
        ArrivalPurse::Owner => {
            format!("Обоз прибыл: {place}. Наёмникам заплачено, что положено.")
        }
    }
}

fn roll_ru(roll: &Roll, n: &SeatNames, human: Option<&str>) -> String {
    let who = n.person(roll.roller);
    let die = d20(roll).map(|(kept, other)| {
        format!(
            "На кости {kept}{}",
            other.map_or_else(String::new, |o| format!(" (из двух: {kept} и {o})"))
        )
    });
    let total = roll.total;
    let worked = if roll.outcome == RollOutcome::Success {
        "вышло"
    } else {
        "не вышло"
    };
    let all = |with: &str| match &die {
        Some(die) => format!("{die}, {with} {total}."),
        None => format!("Всего {total}."),
    };
    match roll.kind {
        RollKind::SkillCheck | RollKind::AbilityCheck => {
            let (skill, ability) = labelled(roll.label);
            let what = match (skill, ability) {
                (Some(skill), _) => skill_ru(skill).to_string(),
                (None, Some(ability)) => format!("проверка: {}", ability_ru(ability)),
                (None, None) => "проверка".into(),
            };
            format!(
                "{who}, {what}: {worked}. {}",
                all(if skill.is_some() {
                    "с навыком"
                } else {
                    "всего"
                })
            )
        }
        RollKind::SavingThrow => {
            let (_, ability) = labelled(roll.label);
            let tries = ability.map_or_else(
                || "пытается устоять".into(),
                |a| format!("пытается устоять ({})", ability_ru(a)),
            );
            format!("{who} {tries}: {worked}. {}", all("всего"))
        }
        RollKind::Attack => {
            let target = roll
                .target
                .filter(|t| !t.is_empty())
                .map_or_else(String::new, |t| format!(" ({})", n.who(t)));
            let outcome = match roll.outcome {
                RollOutcome::CriticalHit => "точное попадание!",
                RollOutcome::Hit => "попал",
                _ => "мимо",
            };
            format!("{who} бьёт{target}: {outcome}. {}", all("всего"))
        }
        RollKind::Initiative => format!("{who}, порядок в бою: {total}."),
        RollKind::Damage => format!("{who}, урон: {total}."),
        RollKind::DamageReduction => reduction_ru(&who, roll, n),
        RollKind::Healing => format!("{who}, лечение: {total}."),
        RollKind::DeathSave => {
            let fights = if human == Some(roll.roller) {
                "Ты борешься".to_string()
            } else {
                format!("{who} борется")
            };
            let holds = if roll.outcome == RollOutcome::Success {
                "держится"
            } else {
                "слабеет"
            };
            format!(
                "{fights} со смертью: {holds}. {}.",
                die.unwrap_or_else(|| format!("Всего {total}"))
            )
        }
        RollKind::LastCharge => {
            let thing = lower(&last_charge_of(roll, n));
            let crumbles = if many_ru(&thing) {
                "рассыпаются"
            } else {
                "рассыпается"
            };
            if roll.outcome == RollOutcome::Success {
                format!("Последний заряд истрачен, но {thing} не {crumbles}. На кости {total}.")
            } else {
                format!("Последний заряд истрачен, и {thing} {crumbles} в прах. На кости {total}.")
            }
        }
        // The attack's line above names whose images they are.
        RollKind::MirrorImage if roll.outcome == RollOutcome::Success => {
            format!("Но это был лишь двойник, и он исчезает. Ему выпало {total}, этого хватило.")
        }
        RollKind::MirrorImage if image_dice(roll) > 1 => {
            format!("Двойники никого не обманули: им выпало самое большее {total}, этого мало.")
        }
        RollKind::MirrorImage => {
            format!("Последний двойник никого не обманул: ему выпало {total}, этого мало.")
        }
        // The recharge rolls are DM only and never reach a seat (CON-71, API-94); the line is for
        // a DM reader only.
        RollKind::Table | RollKind::Recharge | RollKind::ItemRecharge => {
            format!("{who}, жребий: {total}.")
        }
    }
}

/// "Одо гасит урон, самое большее 12.", with the spell that did it, if one did (ENG-102).
fn reduction_ru(who: &str, roll: &Roll, n: &SeatNames) -> String {
    let spell = roll
        .label
        .strip_prefix("damage reduction from ")
        .map(|name| n.thing(&name.to_lowercase().replace([' ', '-'], "_"), name))
        .map_or_else(String::new, |spell| format!(" ({spell})"));
    format!("{who} гасит урон, самое большее {}{spell}.", roll.total)
}

fn ledger_ru(
    from: &str,
    to: &str,
    what: &LedgerGoods,
    reason: LedgerReason,
    n: &SeatNames,
    human: Option<&str>,
) -> String {
    let goods = match what {
        LedgerGoods::Coins { copper } => coins_ru(*copper),
        LedgerGoods::Item { item, quantity } => {
            let more = if *quantity > 1 {
                format!(", {quantity}")
            } else {
                String::new()
            };
            format!("{}{more}", n.thing(item, &titled(item)))
        }
    };
    let payer = n.person(from);
    let taker = n.person(to);
    // A holder that is no one: a wagon, a market, the world.
    let thing = |id: &str| id.contains(':') || id == "world";
    use LedgerReason as R;
    if Some(to) == human {
        return match reason {
            R::Wage => format!("Тебе платят жалованье: {goods}."),
            R::Loot if matches!(what, LedgerGoods::Item { .. }) => {
                format!("В мешке новое: {goods}.")
            }
            R::Loot | R::Theft => format!("Ты забираешь: {goods}."),
            R::Reward => format!("Тебе дают награду: {goods}."),
            _ if thing(from) => format!("Ты получаешь: {goods}."),
            _ => format!("{payer} даёт тебе: {goods}."),
        };
    }
    if Some(from) == human {
        return match reason {
            R::Inn => format!("Ты платишь за постой: {goods}."),
            R::Toll => format!("Ты платишь: {goods}."),
            R::Loot | R::Theft if thing(to) => format!("Ты теряешь: {goods}."),
            R::Loot | R::Theft => format!("{taker} забирает твоё: {goods}."),
            _ if thing(to) => format!("Ты платишь: {goods}."),
            _ => format!("Ты отдаёшь: {goods}; берёт {}.", n.who(to)),
        };
    }
    match reason {
        R::Wage => format!("{taker} получает жалованье: {goods}."),
        R::Toll => format!("{payer} платит: {goods}."),
        R::Inn => format!("{payer} платит за постой: {goods}."),
        R::Loot => format!("{taker} забирает добычу: {goods}."),
        R::Theft => format!(
            "{taker} тайком забирает: {goods}. Обокраден: {}.",
            n.who(from)
        ),
        R::Reward => format!("{taker} получает награду: {goods}."),
        R::Trade => format!("{payer} отдаёт: {goods}; берёт {}.", n.who(to)),
    }
}

fn counted(parts: &[(u32, &str, &str)]) -> Vec<String> {
    parts
        .iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, one, many)| plural(i64::from(*count), one, many, many))
        .collect()
}

/// Coins in Russian: «2 золотых, 5 серебряных».
pub fn coins_ru(copper: u32) -> String {
    let parts = counted(&[
        (copper / 100, "золотой", "золотых"),
        (copper % 100 / 10, "серебряный", "серебряных"),
        (copper % 10, "медный", "медных"),
    ]);
    if parts.is_empty() {
        "ничего".into()
    } else {
        parts.join(", ")
    }
}

/// A purse's own coins in Russian, platinum and electrum kept as they are (B4): «1 платиновый,
/// 3 золотых».
pub fn purse_ru(pp: u32, gp: u32, ep: u32, sp: u32, cp: u32) -> String {
    counted(&[
        (pp, "платиновый", "платиновых"),
        (gp, "золотой", "золотых"),
        (ep, "электрумовый", "электрумовых"),
        (sp, "серебряный", "серебряных"),
        (cp, "медный", "медных"),
    ])
    .join(", ")
}

fn miles_ru(count: u32) -> String {
    plural(i64::from(count), "милю", "мили", "миль")
}

const NUMBERS_EN: [&str; 13] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve",
];

/// Time in English words (decision 0038's number words): "twenty minutes", "four hours", "an
/// hour and a half".
fn duration_en(minutes: u32) -> String {
    if minutes < 60 {
        if minutes == 30 {
            return "half an hour".into();
        }
        const TENS: [&str; 6] = ["", "ten", "twenty", "thirty", "forty", "fifty"];
        if minutes > 0 && minutes.is_multiple_of(10) {
            return format!("{} minutes", TENS[(minutes / 10) as usize]);
        }
        return format!("{minutes} minute{}", if minutes == 1 { "" } else { "s" });
    }
    let (hours, rest) = (minutes / 60, minutes % 60);
    let h = if hours == 1 {
        "an hour".to_string()
    } else {
        format!(
            "{} hours",
            NUMBERS_EN
                .get(hours as usize)
                .map_or_else(|| hours.to_string(), |w| (*w).into())
        )
    };
    match rest {
        0 => h,
        30 if hours == 1 => "an hour and a half".into(),
        30 => format!("{h} and a half"),
        _ => format!("{h} and {}", duration_en(rest)),
    }
}

const HOURS_RU: [&str; 13] = [
    "",
    "час",
    "два часа",
    "три часа",
    "четыре часа",
    "пять часов",
    "шесть часов",
    "семь часов",
    "восемь часов",
    "девять часов",
    "десять часов",
    "одиннадцать часов",
    "двенадцать часов",
];

/// Time in Russian words: «двадцать минут», «четыре часа», «полтора часа»; `accusative` for
/// «теряет минуту».
fn duration_ru(minutes: u32, accusative: bool) -> String {
    if minutes < 60 {
        let words = match minutes {
            10 => "десять минут",
            15 => "четверть часа",
            20 => "двадцать минут",
            30 => "полчаса",
            40 => "сорок минут",
            45 => "три четверти часа",
            50 => "пятьдесят минут",
            _ => {
                let said = plural(i64::from(minutes), "минута", "минуты", "минут");
                return match said.strip_suffix("минута") {
                    Some(head) if accusative => format!("{head}минуту"),
                    _ => said,
                };
            }
        };
        return words.into();
    }
    let (hours, rest) = (minutes / 60, minutes % 60);
    if hours == 1 && rest == 30 {
        return "полтора часа".into();
    }
    let h = HOURS_RU.get(hours as usize).map_or_else(
        || plural(i64::from(hours), "час", "часа", "часов"),
        |w| (*w).into(),
    );
    match rest {
        0 => h,
        30 => format!("{h} с половиной"),
        _ => format!("{h} и {}", duration_ru(rest, accusative)),
    }
}

/// Each watch of the day, as the seat says it (TS `WATCH_RU`).
pub fn watch_ru(watch: Watch) -> &'static str {
    match watch {
        Watch::SmallHours => "глухая ночь",
        Watch::Dawn => "рассвет",
        Watch::Morning => "утро",
        Watch::Afternoon => "день",
        Watch::Evening => "вечер",
        Watch::Night => "ночь",
    }
}

/// Each ability in Russian (TS `ABILITY_RU`).
pub fn ability_ru(ability: Ability) -> &'static str {
    match ability {
        Ability::Strength => "Сила",
        Ability::Dexterity => "Ловкость",
        Ability::Constitution => "Выносливость",
        Ability::Intelligence => "Интеллект",
        Ability::Wisdom => "Мудрость",
        Ability::Charisma => "Обаяние",
    }
}

pub(crate) fn damage_ru(damage: DamageType) -> &'static str {
    match damage {
        DamageType::Acid => "кислота",
        DamageType::Bludgeoning => "дробящий удар",
        DamageType::Cold => "холод",
        DamageType::Fire => "огонь",
        DamageType::Force => "чистая сила",
        DamageType::Lightning => "молния",
        DamageType::Necrotic => "тьма",
        DamageType::Piercing => "колющий удар",
        DamageType::Poison => "яд",
        DamageType::Psychic => "удар по разуму",
        DamageType::Radiant => "свет",
        DamageType::Slashing => "рубящий удар",
        DamageType::Thunder => "гром",
    }
}

/// Each condition's line when it starts and ends; its name is [`crate::words::condition_ru`].
fn condition_lines(condition: Condition) -> (&'static str, &'static str) {
    match condition {
        Condition::Blinded => ("ничего не видит", "снова видит"),
        Condition::Charmed => ("под чарами", "больше не под чарами"),
        Condition::Deafened => ("ничего не слышит", "снова слышит"),
        Condition::Frightened => ("боится", "больше не боится"),
        Condition::Grappled => ("в захвате", "высвобождается"),
        Condition::Incapacitated => ("не может действовать", "снова может действовать"),
        Condition::Invisible => ("исчезает из виду", "снова на виду"),
        Condition::Paralyzed => ("не может пошевелиться", "снова может двигаться"),
        Condition::Petrified => ("обращается в камень", "снова из плоти"),
        Condition::Poisoned => ("страдает от яда", "больше не страдает от яда"),
        Condition::Prone => ("падает на землю", "поднимается на ноги"),
        Condition::Restrained => ("не может сдвинуться с места", "снова может двигаться"),
        Condition::Stunned => ("в оглушении, не может действовать", "приходит в себя"),
        Condition::Unconscious => ("без сознания", "приходит в себя"),
    }
}

fn concentration_ru(reason: ConcentrationEndReason) -> &'static str {
    match reason {
        ConcentrationEndReason::Replaced => ": берётся за другое",
        ConcentrationEndReason::FailedSave => ": сбит удар",
        ConcentrationEndReason::Incapacitated => ": без сил",
        ConcentrationEndReason::Expired => ": время вышло",
        ConcentrationEndReason::Ended => "",
    }
}

/// How a used-up thing was used, and what it is called inside the line. A thing the lines file
/// has no use for is only put to use.
fn used_thing(item: &str, n: &SeatNames) -> (&'static str, String) {
    match crate::things::used(item, n.language) {
        Some(u) => (u.by, u.said),
        None => ("use", n.thing(item, &titled(item)).to_lowercase()),
    }
}

/// Whether a thing is held rather than worn.
fn in_hand(item: &str) -> bool {
    use nat20_seat_contract::SeatThingKind as Kind;
    matches!(crate::things::kind_of(item), Kind::Weapon | Kind::Shield)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::seat_data::sheet_data;

    /// Kit's Thaumaturgy as the engine logs it, with the words it leaves to the Narrator.
    fn thaumaturgy(narrated: Option<&str>) -> Event {
        serde_json::from_value(serde_json::json!({
            "seq": 5, "scene": "yard", "visibility": {"scope": "public"},
            "text": "kit uses Thaumaturgy: Invisible Hand.", "kind": "action", "actor": "kit",
            "option_id": "cast/thaumaturgy", "name": "Thaumaturgy: Invisible Hand",
            "targets": ["kit"], "narrated": narrated,
        }))
        .expect("an event")
    }

    /// CON-112: the Narrator reads what a cast does under its line, and a seat whose Narrator
    /// failed prints the same words, in its own language.
    #[test]
    fn what_the_engine_leaves_to_the_narrator_is_told_in_its_words() {
        let words = "A minor wonder within 30 feet.";
        let names = |language| SeatNames::new(language, Vec::new(), PeopleBook::default());
        let cast = thaumaturgy(Some(words));
        assert_eq!(
            told_line(&cast),
            "kit uses Thaumaturgy: Invisible Hand.\n  narrated: A minor wonder within 30 feet."
        );
        assert_eq!(
            narrated_words(&cast, &names(Language::En)).as_deref(),
            Some("The rule says: “A minor wonder within 30 feet.”")
        );
        let ru = narrated_words(&cast, &names(Language::Ru)).expect("Russian words");
        let named = ru.starts_with("Правило говорит: «") && ru.ends_with('»');
        assert!(named, "{ru}");
        assert!(!ru.contains(|c: char| c.is_ascii_alphabetic()), "{ru}");
        let names_ru = names(Language::Ru);
        let ctx = SeatContext {
            names: &names_ru,
            human: None,
            site: SeatSite::Seat,
            party: None,
            card: None,
        };
        let line = seat_line(&cast, &ctx).unwrap_or_default();
        assert!(
            line.ends_with(": чудотворство, хлопнувшая дверь."),
            "{line}"
        );
        // Two acts of one item share an option id: the English words say which it was (CON-112).
        let whistle = "Break the whistle: a large flock of birds comes to surround you.";
        let mut broken = thaumaturgy(Some(whistle));
        if let EventKind::Action {
            option_id, name, ..
        } = &mut broken.kind
        {
            option_id.0 = "use/birdsong_whistle".into();
            *name = "Birdsong Whistle".into();
        }
        let ru = narrated_words(&broken, &names_ru).expect("Russian words");
        assert!(ru.contains("Сломать свисток"), "{ru}");
        let card = names_ru.summary("use/birdsong_whistle/0", Some(whistle));
        assert!(card.is_some_and(|c| c.starts_with("Сломать свисток")));
        let resolved = thaumaturgy(None);
        assert_eq!(told_line(&resolved), event_line(&resolved));
        assert_eq!(narrated_words(&resolved, &names(Language::En)), None);
    }

    /// A blow that let two kinds of damage through names both; one kind reads as before (API-114).
    #[test]
    fn a_blow_names_every_kind_of_damage() {
        let line = |language, parts: serde_json::Value| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let event: Event = serde_json::from_value(serde_json::json!({
                "seq": 1, "scene": "cellar", "text": "goblin_1 takes damage.",
                "kind": "damage_taken", "visibility": {"scope": "public"},
                "target": "goblin_1", "amount": 10, "damage_type": "piercing", "parts": parts,
            }))
            .expect("an event");
            let ctx = SeatContext {
                names: &names,
                human: Some("reed"),
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).expect("a line")
        };
        let two = serde_json::json!([
            { "damage_type": "piercing", "amount": 8 }, { "damage_type": "force", "amount": 2 },
        ]);
        let ru = line(Language::Ru, two);
        assert!(
            ru.ends_with("получает урон: 10 (колющий удар 8, чистая сила 2)."),
            "{ru}"
        );
        let ru = line(Language::Ru, serde_json::json!([]));
        assert!(ru.ends_with("получает урон: 10 (колющий удар)."), "{ru}");
    }

    /// The dice that take damage off say how much they could, and which spell it was (ENG-102).
    #[test]
    fn dice_that_take_damage_off_say_how_much_they_could() {
        let line = |label: &str, total: i32| {
            let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
            let event: Event = serde_json::from_value(serde_json::json!({
                "seq": 8, "scene": "yard", "text": "odo rolls damage reduction.",
                "kind": "roll", "visibility": {"scope": "public"},
                "roll": {
                    "view": "player", "id": "r8", "kind": "damage_reduction", "roller": "odo",
                    "label": label, "dice": [], "total": total, "outcome": "value",
                    "advantage": "normal",
                },
            }))
            .expect("an event");
            let ctx = SeatContext {
                names: &names,
                human: Some("bren"),
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).expect("a line")
        };
        let deflect = line("damage reduction", 12);
        assert!(
            deflect.ends_with(" гасит урон, самое большее 12."),
            "{deflect}"
        );
        let spell = line("damage reduction from Resistance", 3);
        assert!(
            spell.ends_with(" гасит урон, самое большее 3 (Стойкость)."),
            "{spell}"
        );
    }

    /// What a search turned up, at the seat: a purse, things with how many, or nothing (API-116).
    #[test]
    fn a_search_names_what_the_fallen_carry() {
        let line = |language, coins: serde_json::Value, items: serde_json::Value| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let event: Event = serde_json::from_value(serde_json::json!({
                "seq": 1, "scene": "cellar", "text": "the engine's own line", "kind": "searched",
                "visibility": {"scope": "public"},
                "actor": "bren", "from": "goblin_5", "coins": coins, "items": items,
            }))
            .expect("an event");
            let ctx = SeatContext {
                names: &names,
                human: Some("bren"),
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).expect("a line")
        };
        let purse = serde_json::json!({ "cp": 0, "sp": 2, "ep": 0, "gp": 1, "pp": 0 });
        let empty = serde_json::json!({ "cp": 0, "sp": 0, "ep": 0, "gp": 0, "pp": 0 });
        let things = serde_json::json!([{ "item": "potion_of_healing", "quantity": 2 }]);
        let none = serde_json::json!([]);
        assert_eq!(
            line(Language::En, purse.clone(), things.clone()),
            "Bren searches goblin 5: a purse with 1 gold piece and 2 silver pieces in it, Potion of Healing ×2."
        );
        assert_eq!(
            line(Language::En, empty.clone(), none.clone()),
            "Bren searches goblin 5 and finds nothing worth taking."
        );
        let ru = line(Language::Ru, purse, things);
        assert!(ru.contains("кошель, а в нём 1 золотой"), "{ru}");
        assert!(ru.ends_with(" ×2."), "{ru}");
        let words = ru.replace("Bren", "");
        assert!(!words.contains(|c: char| c.is_ascii_alphabetic()), "{ru}");
        let ru = line(Language::Ru, empty, none);
        assert!(ru.ends_with(". Ничего стоящего."), "{ru}");
    }

    /// The experience line says why it is less, or more, than the fight was worth (API-117).
    #[test]
    fn experience_says_who_paid_half_and_who_paid_the_rest() {
        let foes = |list: &[&str]| -> Vec<Handle> {
            list.iter().map(|foe| Handle((*foe).into())).collect()
        };
        let en = SeatNames::new(Language::En, Vec::new(), PeopleBook::default());
        let ru = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        let (two, one) = (foes(&["rat_1", "rat_2"]), foes(&["boss"]));

        assert_eq!(paid_en(&[], &[], &en), "");
        assert_eq!(paid_ru(&[], &[], &ru), "");
        assert_eq!(
            paid_en(&two, &[], &en),
            " Rat 1 and rat 2 are still alive, so they bring only half of theirs."
        );
        assert_eq!(
            paid_en(&one, &two, &en),
            " Boss is still alive, so that is only half of what it was worth. \
             Rat 1 and rat 2 did not get away this time."
        );
        let said = paid_ru(&two, &one, &ru);
        assert!(
            said.starts_with(" За тех, кто уцелел, только половина: "),
            "{said}"
        );
        assert!(
            said.contains(". А эти на сей раз не ушли: ") && said.ends_with('.'),
            "{said}"
        );
    }

    /// A Ritual is named apart from the same spell cast from a slot (ENG-83).
    #[test]
    fn a_ritual_says_so_in_russian() {
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        let slot = names.option("cast/unseen_servant/1", "Unseen Servant");
        let ritual = names.option("cast/unseen_servant/1/ritual", "Unseen Servant (Ritual)");
        assert_eq!(ritual, format!("{slot} (ритуал)"));
    }

    /// What a weapon's own way did to a foe is told in plain words, at the seat of whoever struck
    /// too, and a spell's effect goes by the spell's Russian name (CON-112).
    #[test]
    fn an_effect_laid_on_a_foe_is_told_in_plain_words() {
        let line = |language, kind: &str, effect: &str, human: Option<&str>| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let event: Event = serde_json::from_value(serde_json::json!({
                "seq": 1, "scene": "yard", "text": "the engine's own line", "kind": kind,
                "visibility": {"scope": "owner", "handle": "goblin", "also": "bren"},
                "target": "goblin", "effect": effect, "name": "Sap", "source": "bren",
            }))
            .expect("an event");
            let ctx = SeatContext {
                names: &names,
                human,
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).unwrap_or_default()
        };
        for effect in ["mastery/sap", "mastery/slow", "mastery/vex"] {
            for kind in ["effect_started", "effect_ended"] {
                let ru = line(Language::Ru, kind, effect, Some("bren"));
                assert!(!ru.contains(|c: char| c.is_ascii_alphabetic()), "{ru}");
                let en = line(Language::En, kind, effect, Some("bren"));
                assert!(en.starts_with("Goblin "), "{en}");
            }
        }
        let vex = |human| line(Language::En, "effect_started", "mastery/vex", human);
        assert!(vex(Some("bren")).contains("your next attack"));
        assert!(vex(None).contains("Bren's next attack"));
        let bane = line(Language::Ru, "effect_started", "spell/bane", None);
        assert!(!bane.contains("Sap"), "{bane}");
    }

    /// An attack with any SRD weapon reads in Russian, and with a line that explains it; only six
    /// weapons have a phrase of their own (API-83).
    #[test]
    fn every_weapon_attack_reads_in_russian() {
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        let pushes = ["greatclub", "pike", "warhammer", "heavy_crossbow"];
        let mut read = 0;
        for weapon in [
            "battleaxe",
            "blowgun",
            "club",
            "dagger",
            "dart",
            "flail",
            "glaive",
            "greataxe",
            "greatclub",
            "greatsword",
            "halberd",
            "hand_crossbow",
            "handaxe",
            "heavy_crossbow",
            "javelin",
            "lance",
            "light_crossbow",
            "light_hammer",
            "longbow",
            "longsword",
            "mace",
            "maul",
            "morningstar",
            "musket",
            "pike",
            "pistol",
            "quarterstaff",
            "rapier",
            "scimitar",
            "shortbow",
            "shortsword",
            "sickle",
            "sling",
            "spear",
            "trident",
            "war_pick",
            "warhammer",
            "whip",
        ] {
            for attack in [
                "melee_attack",
                "ranged_attack",
                "melee_push_attack",
                "cleave",
            ] {
                if attack == "melee_push_attack" && !pushes.contains(&weapon) {
                    continue;
                }
                let id = format!("{attack}/{weapon}");
                let name = names.option(&id, "English attack");
                let line = names.summary(&id, None).unwrap_or_default();
                for words in [&name, &line] {
                    assert!(!words.is_empty(), "{id}");
                    assert!(
                        !words.contains(|c: char| c.is_ascii_alphabetic()),
                        "{id}: {words}"
                    );
                }
                read += 1;
            }
        }
        assert_eq!(read, 38 * 3 + 4);
        let name = |id| names.option(id, "English attack");
        assert_eq!(name("ranged_attack/longbow"), "Выстрел (длинный лук)");
        assert_eq!(name("ranged_attack/javelin"), "Бросок (метательное копьё)");
        assert_eq!(
            name("melee_push_attack/warhammer"),
            "Удар с отбрасыванием (боевой молот)"
        );
        assert_eq!(name("cleave/greataxe"), "Тем же взмахом (секира)");
        // Nobody's weapon by that name: the engine's own name stays.
        assert_eq!(name("melee_attack/dire_wolf_bite"), "English attack");
    }

    /// A goblin a blow knocks away didn't walk: the seat says so, and so does the fact the Narrator
    /// reads (CON-127). It was told that nobody moved.
    #[test]
    fn a_shove_is_no_step_of_ones_own() {
        let mover = |who: &str, forced: bool, pulled: bool| -> Event {
            let at = serde_json::json!({"x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0});
            let mut event = serde_json::json!({
                "seq": 1, "scene": "yard", "text": "goblin is sent flying.", "kind": "moved",
                "visibility": {"scope": "public"}, "actor": who, "from": at, "to": at,
            });
            if forced {
                event["forced"] = true.into();
            }
            if pulled {
                event["pulled"] = true.into();
                event["text"] = "goblin is dragged closer.".into();
            }
            serde_json::from_value(event).expect("an event")
        };
        let line = |language, pulled| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let ctx = SeatContext {
                names: &names,
                human: None,
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&mover("goblin", true, pulled), &ctx).unwrap_or_default()
        };
        assert_eq!(line(Language::Ru, false), "Гоблин отлетает прочь.");
        assert_eq!(line(Language::En, false), "Goblin is sent flying.");
        assert_eq!(
            line(Language::Ru, true),
            "Гоблин скользит по земле, всё ближе к врагу."
        );
        assert_eq!(line(Language::En, true), "Goblin is dragged closer.");
        let fact =
            |events: &[Event]| crate::briefing::render(&[crate::table_loop::moved_line(events)]);
        let shoved = fact(&[mover("goblin", true, false)]);
        assert!(shoved.starts_with("Driven or dragged out of their place"));
        assert!(
            shoved.contains("goblin. Nobody else changed place"),
            "{shoved}"
        );
        let both = fact(&[mover("goblin", true, false), mover("bren", false, false)]);
        assert!(both.contains("Moved in these lines: bren."), "{both}");
        assert!(fact(&[]).starts_with("Nobody moved"));
    }

    /// A thing used up is told by what it is for: a flask is thrown, a scroll read, a potion drunk
    /// or held out to someone (CON-117). Before, all but a light were drunk.
    #[test]
    fn a_used_thing_is_told_by_its_use() {
        let line = |language, item: &str, target: &str| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let event: Event = serde_json::from_value(serde_json::json!({
                "seq": 1, "scene": "yard", "text": "", "visibility": {"scope": "public"},
                "kind": "item_used", "actor": "bren", "item": item, "target": target,
            }))
            .expect("an event");
            let ctx = SeatContext {
                names: &names,
                human: None,
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).unwrap_or_default()
        };
        for (item, target, ru, en) in [
            ("torch", "bren", "зажигает факел.", "lights the torch."),
            ("acid", "goblin", "бросает ", "throws the "),
            (
                "spell_scroll_bless",
                "bren",
                "читает свиток «Благословение».",
                "reads the scroll of bless.",
            ),
            (
                "curare",
                "bren",
                "берёт кураре и смазывает оружие.",
                "coats a blade with the curare.",
            ),
            (
                "potion_of_healing",
                "bren",
                "выпивает зелье лечения.",
                "drinks the potion of healing.",
            ),
            (
                "potion_of_healing",
                "kit",
                "протягивает зелье лечения, и ",
                " the potion of healing.",
            ),
        ] {
            let said = line(Language::Ru, item, target);
            assert!(said.contains(ru), "{said}");
            let said = line(Language::En, item, target);
            assert!(said.contains(en), "{said}");
        }
    }

    /// A second option of one id carries a number at its end; it is called the same.
    #[test]
    fn a_numbered_option_keeps_its_russian_name() {
        let options = &ru_dictionary().options;
        let name = |id: &str| by_option(options, id).map(String::as_str);
        assert_eq!(name("cast/healing_word/1"), Some("Целебное слово"));
        assert_eq!(name("cast/healing_word/1/1"), Some("Целебное слово"));
        assert_eq!(name("cast/healing_word/x"), None);
    }

    /// A spell picked at a level-up is called the same when it is cast.
    #[test]
    fn a_spell_with_no_option_entry_reads_as_on_the_level_up_page() {
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        assert_eq!(names.option("cast/bane/1", "Bane"), "Порча");
        assert_eq!(
            names.summary("cast/bane/2", Some("English")),
            names.level_up_line("bane", None)
        );
        // Cast with a weapon in hand, one option for each
        assert_eq!(
            names.option("cast/true_strike", "True Strike (Longsword)"),
            "Верный удар (длинный меч)"
        );
        assert_eq!(
            names.option("cast/true_strike", "True Strike (Light Crossbow)"),
            "Верный удар (лёгкий арбалет)"
        );
        assert_eq!(names.variant("chromatic_orb/cold", "Cold"), "холод");
        assert_eq!(names.variant("hex/strength", "Strength"), "сила");
        // Its own entry wins, and an option that casts nothing keeps the engine's name
        assert_eq!(names.option("cast/guidance", "Guidance"), "Напутствие");
        assert_eq!(names.option("bane", "Bane"), "Bane");
    }

    /// Every feature the engine has a line for has a Russian name and line at the seat, and every
    /// spell and feature on a recorded sheet is told in both languages (CHR-33).
    #[test]
    fn every_feature_and_spell_of_a_sheet_is_told_in_russian() {
        let names = |language| SeatNames::new(language, Vec::new(), PeopleBook::default());
        let (ru, en) = (names(Language::Ru), names(Language::En));
        let russian = |text: &str| text.chars().any(|c| ('а'..='я').contains(&c));
        let lines: serde_json::Value = serde_json::from_str(include_str!(
            "../../nat20-api-server/src/adapter/powers.json"
        ))
        .expect("the engine's lines");
        for id in lines["features"].as_object().expect("a map").keys() {
            assert!(
                russian(&ru.thing(id, "English")),
                "{id} has no Russian name"
            );
            assert!(ru.feature_line(id, None).is_some(), "{id} has no line");
        }
        let mut told = 0;
        for recorded in [
            include_str!("../../../contract/fixtures/pregens.jsonl"),
            include_str!("../../../contract/fixtures/paladin.jsonl"),
            include_str!("../../../contract/fixtures/monk.jsonl"),
            include_str!("../../../contract/fixtures/level_four.jsonl"),
        ] {
            for line in recorded.lines() {
                let step: serde_json::Value = serde_json::from_str(line).expect("a step");
                let sheet = &step["response"]["result"]["sheet"];
                let Ok(sheet) = serde_json::from_value(sheet.clone()) else {
                    continue;
                };
                let (ru, en) = (
                    sheet_data(&sheet, &ru, &BTreeMap::new()),
                    sheet_data(&sheet, &en, &BTreeMap::new()),
                );
                let ids = (sheet.spells.iter().map(|s| &s.id))
                    .chain(sheet.features.iter().map(|f| &f.id));
                for id in ids {
                    assert!(russian(&ru.shown[id]), "{id} is named {}", ru.shown[id]);
                    assert!(russian(&ru.told[id]), "{id} has no Russian line");
                    assert!(!russian(&en.told[id]), "{id} has no English line");
                    told += 1;
                }
            }
        }
        assert!(told > 60, "only {told} told");
    }

    /// Every choice the recorded level-ups offer has its Russian name and line, so a core pin that
    /// adds spells brings their words (Codex on table #986).
    #[test]
    fn every_recorded_level_up_choice_reads_in_russian() {
        let words = ru_dictionary();
        let mut offered = 0;
        let fixtures = concat!(
            include_str!("../../../contract/fixtures/level_up.jsonl"),
            include_str!("../../../contract/fixtures/level_four.jsonl"),
            include_str!("../../../contract/fixtures/gifts.jsonl"),
            include_str!("../../../contract/fixtures/wilds.jsonl"),
            include_str!("../../../contract/fixtures/spell_swap.jsonl"),
            include_str!("../../../contract/fixtures/feat_swap.jsonl"),
            include_str!("../../../contract/fixtures/invocation_swap.jsonl"),
            include_str!("../../../contract/fixtures/spellbook.jsonl"),
            include_str!("../../../contract/fixtures/morning_spells.jsonl"),
        );
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        for line in fixtures.lines() {
            let line: serde_json::Value = serde_json::from_str(line).expect("a fixture line");
            if let Some(label) = line.pointer("/response/result/choice/label") {
                let label = names.level_up_label(label.as_str().expect("a label"));
                assert_ne!(label, "выбор", "{line}");
                assert!(
                    !label.contains(|c: char| c.is_ascii_alphabetic()),
                    "{label}"
                );
            }
            let options = line.pointer("/response/result/choice/options");
            for option in options.and_then(|o| o.as_array()).into_iter().flatten() {
                let id = option["id"].as_str().expect("an option id");
                assert!(words.things.contains_key(id), "{id} has no Russian name");
                assert!(words.level_up.contains_key(id), "{id} has no Russian line");
                let summary = option["summary"].as_str().unwrap_or_default();
                assert!(
                    !summary.contains(" after: ") || score_ru(summary).is_some(),
                    "{id}: {summary}"
                );
                offered += 1;
            }
        }
        assert!(offered > 0);
    }

    #[test]
    fn a_spell_learned_for_another_is_asked_by_its_name() {
        let label = "What to learn instead of Fire Bolt";
        let names = |language| SeatNames::new(language, Vec::new(), PeopleBook::default());
        assert_eq!(names(Language::En).level_up_label(label), label);
        assert_eq!(
            names(Language::Ru).level_up_label(label),
            "что выучить вместо заклинания «Огненная искра»"
        );
        for feat in ["Druidic Warrior", "Blessed Warrior"] {
            let label = format!("{feat}: a cantrip to trade for another");
            assert_ne!(names(Language::Ru).level_up_label(&label), "выбор");
        }
        assert_eq!(
            names(Language::Ru).level_up_label("What to take instead of Quickened Spell"),
            "на что сменить «Быстрые чары»"
        );
        for (invocation, ru) in [
            ("Devil's Sight", "Взгляд дьявола"),
            (
                "Agonizing Blast (Chill Touch)",
                "Мучительный удар (могильное касание)",
            ),
        ] {
            let label = format!("What to take instead of {invocation}");
            let asked = names(Language::Ru).level_up_label(&label);
            assert_eq!(asked, format!("на что сменить «{ru}»"));
        }
        assert_eq!(names(Language::Ru).level_up_label("Something new"), "выбор");
    }

    #[test]
    fn an_ability_point_says_the_score_before_and_after_in_russian() {
        assert_eq!(
            score_ru("Words and presence. 17 now, 18 after: +4 to its rolls, up from +3.")
                .as_deref(),
            Some("Сейчас 17, станет 18: к броскам +4 вместо +3.")
        );
        assert_eq!(
            score_ru("Force and lifting. 8 now, 9 after: its rolls stay at -1 until 10.")
                .as_deref(),
            Some("Сейчас 8, станет 9: к броскам по-прежнему -1, пока не дойдёт до 10.")
        );
        assert_eq!(
            score_ru("You move first. Your next attack hits harder."),
            None
        );
    }

    #[test]
    fn a_handle_splits_as_the_ts_patterns_split_it() {
        assert_eq!(kind_of("draft_horse_1_2"), "draft_horse");
        assert_eq!(kind_of("goblin"), "goblin");
        assert_eq!(kind_of("a__1"), "a_");
        assert_eq!(kind_of("_5"), "");
        assert_eq!(stem_of("draft_horse_1_2"), ("draft_horse_1", Some("2")));
        assert_eq!(stem_of("wolf"), ("wolf", None));
        assert_eq!(stem_of("_5"), ("", Some("5")));
    }

    /// A condition's start or end line at a Russian seat, for a wolf (not the human).
    fn ru_condition_line(kind: &str, condition: &str) -> String {
        let event: Event = serde_json::from_value(serde_json::json!({
            "condition": condition, "kind": kind, "round": 1, "scene": "s1", "seq": 1,
            "target": "wolf", "text": "", "visibility": {"scope": "public"}
        }))
        .expect("a condition event");
        let names = SeatNames::new(Language::Ru, Vec::new(), PeopleBook::default());
        let ctx = SeatContext {
            names: &names,
            human: None,
            site: SeatSite::Seat,
            party: None,
            card: None,
        };
        seat_line(&event, &ctx).expect("a line")
    }

    /// The ground's lines at the seat (Vera on table #854): the Narrator tells a drop, so the seat
    /// adds no second line for it; a take names who has the thing now, the human's in the found
    /// line's words, and the rope's Russian name.
    #[test]
    fn a_drop_is_told_once_and_a_take_names_who_has_it() {
        let line = |language: Language, kind: &str, actor: &str, item: &str| {
            let event: Event = serde_json::from_value(serde_json::json!({
                "actor": actor, "handle": format!("{item}_1"), "item": item, "kind": kind,
                "scene": "s3", "seq": 1, "text": "", "visibility": {"scope": "public"}
            }))
            .expect("an item event");
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let ctx = SeatContext {
                names: &names,
                human: Some("bren"),
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx)
        };
        assert_eq!(
            line(Language::Ru, "item_dropped", "goblin", "scimitar"),
            None
        );
        assert_eq!(
            line(Language::En, "item_dropped", "goblin", "scimitar"),
            None
        );
        for kind in ["item_equipped", "item_unequipped"] {
            assert_eq!(line(Language::Ru, kind, "bren", "scimitar"), None);
            assert_eq!(line(Language::En, kind, "bren", "scimitar"), None);
        }
        assert_eq!(
            line(Language::Ru, "item_picked_up", "bren", "scimitar").as_deref(),
            Some("В мешке новое: сабля.")
        );
        assert_eq!(
            line(Language::Ru, "item_picked_up", "goblin", "rope").as_deref(),
            Some("Гоблин забирает: верёвка.")
        );
        assert_eq!(
            line(Language::En, "item_picked_up", "bren", "scimitar").as_deref(),
            Some("New in your pack: Scimitar.")
        );
    }

    /// The log's lines for gear (API-90): a blade is taken in hand, a cloak put on.
    #[test]
    fn the_log_says_what_is_held_and_what_is_worn() {
        let line = |language: Language, kind: &str, item: &str| {
            let event: Event = serde_json::from_value(serde_json::json!({
                "actor": "bren", "item": item, "kind": kind,
                "scene": "s3", "seq": 1, "text": "", "visibility": {"scope": "public"}
            }))
            .expect("an item event");
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let ctx = SeatContext {
                names: &names,
                human: Some("maren"),
                site: SeatSite::Log,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).expect("the log has a line")
        };
        let (on, off) = ("item_equipped", "item_unequipped");
        assert_eq!(
            line(Language::En, on, "longsword"),
            "Bren takes up the longsword."
        );
        assert_eq!(line(Language::En, on, "cloak"), "Bren puts on the cloak.");
        assert_eq!(
            line(Language::En, off, "shield"),
            "Bren puts the shield away."
        );
        assert!(line(Language::Ru, on, "scimitar").ends_with(" берёт в руки: сабля."));
        assert!(line(Language::Ru, on, "cloak").contains(" надевает: "));
        assert!(line(Language::Ru, off, "scimitar").ends_with(" убирает: сабля."));
    }

    /// A sound laid at a place (API-115): the log has its line in both languages, the story none,
    /// since the map shows it and the Narrator tells it.
    #[test]
    fn the_log_keeps_what_is_heard_and_who_heeds_it() {
        let line = |language: Language, site: SeatSite, kind: serde_json::Value| {
            let mut event = serde_json::json!({
                "mark": "squeal", "name": "визг зайца", "scene": "s3", "seq": 1,
                "text": "engine text", "visibility": {"scope": "public"}
            });
            let more = kind.as_object().expect("fields").clone();
            event.as_object_mut().expect("an object").extend(more);
            let event: Event = serde_json::from_value(event).expect("a mark event");
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let ctx = SeatContext {
                names: &names,
                human: Some("maren"),
                site,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx)
        };
        let laid = serde_json::json!({
            "kind": "mark_laid", "mark_kind": "sound",
            "position_ft": {"x_ft": 0.0, "y_ft": 0.0, "z_ft": 0.0}
        });
        let heeded = serde_json::json!({"kind": "mark_noticed", "noticed": ["kit"]});
        let ignored = serde_json::json!({"kind": "mark_noticed", "noticed": []});
        let gone = serde_json::json!({"kind": "mark_gone"});
        for (kind, starts) in [
            (laid, "Слышно: визг зайца."),
            (heeded, "Замечают (визг зайца): "),
            (ignored, "Больше никто не замечает: визг зайца."),
            (gone, "Больше нет: визг зайца."),
        ] {
            let ru = line(Language::Ru, SeatSite::Log, kind.clone()).expect("a Russian line");
            assert!(ru.starts_with(starts), "{ru}");
            assert!(line(Language::En, SeatSite::Log, kind.clone()).is_some());
            assert_eq!(line(Language::Ru, SeatSite::Seat, kind.clone()), None);
            assert_eq!(line(Language::En, SeatSite::Seat, kind), None);
        }
    }

    /// The lines for a thing's bond, its last charge and its end (API-94): "serves", never
    /// "attuned", and no number but the die's.
    #[test]
    fn a_thing_serves_you_and_may_crumble() {
        let line = |language: Language, mut event: serde_json::Value| -> Option<String> {
            event["scene"] = "s3".into();
            event["seq"] = 1.into();
            event["text"] = "".into();
            event["visibility"] = serde_json::json!({"scope": "public"});
            let event: Event = serde_json::from_value(event).expect("an event");
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let ctx = SeatContext {
                names: &names,
                human: Some("bren"),
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx)
        };
        let bond =
            |item: &str| serde_json::json!({"kind": "attuned", "actor": "bren", "item": item});
        let end = |reason: &str| {
            serde_json::json!({
                "kind": "attunement_ended", "actor": "bren", "item": "cloak", "reason": reason
            })
        };
        let last = |total: i32, outcome: &str| {
            serde_json::json!({"kind": "roll", "roll": {
                "view": "player", "id": "r7", "kind": "last_charge", "roller": "bren",
                "label": "the last charge of Wand of Magic Missiles",
                "advantage": "normal", "total": total, "outcome": outcome,
                "dice": [{"source": "1d20", "dice": "1d20", "kept": total, "results": [total]}]
            }})
        };
        let en = |e: serde_json::Value| line(Language::En, e).expect("a line");
        let ru = |e: serde_json::Value| line(Language::Ru, e).expect("a line");
        assert_eq!(
            en(bond("cloak")),
            "The cloak now serves you, at full power."
        );
        assert_eq!(
            en(bond("boots_of_the_winterlands")),
            "The boots of the winterlands now serve you, at full power."
        );
        assert_eq!(
            en(end("choice")),
            "The cloak no longer serves you, but you still have it."
        );
        assert_eq!(en(end("not_carried")), "The cloak no longer serves you.");
        assert!(ru(bond("cloak")).ends_with(" теперь служит тебе в полную силу."));
        assert!(ru(end("choice")).ends_with(" больше не служит тебе, но остаётся у тебя."));
        assert!(many_ru("Сапоги зимних земель") && !many_ru("Плащ защиты"));
        assert_eq!(
            en(last(1, "failure")),
            "The last charge is spent, and the wand of magic missiles crumbles to dust. The die shows 1."
        );
        assert!(ru(last(12, "success")).ends_with(" не рассыпается. На кости 12."));
        // The roll's line has told it, or the Narrator will: no second line at the seat.
        let gone = serde_json::json!({"kind": "item_destroyed", "actor": "bren", "item": "cloak"});
        assert_eq!(line(Language::En, gone.clone()), None);
        assert_eq!(line(Language::Ru, gone), None);
    }

    /// A hit that lands on an image (CON-126) is told as that, not as a roll that worked; one
    /// that no image took says so (ENG-94).
    #[test]
    fn a_hit_on_an_image_or_past_it_reads_in_both_languages() {
        let line = |language, outcome: &str, results: &[u32]| {
            let names = SeatNames::new(language, Vec::new(), PeopleBook::default());
            let event: Event = serde_json::from_value(serde_json::json!({
                "seq": 7, "text": "", "visibility": {"scope": "public"}, "kind": "roll",
                "roll": {
                    "view": "player", "id": "r7", "kind": "mirror_image", "roller": "ilsa",
                    "label": "for an image to take the hit", "advantage": "normal",
                    "total": results.iter().max(), "outcome": outcome,
                    "dice": [{"source": "Mirror Image", "dice": format!("{}d6", results.len()),
                        "kept": results.iter().max(), "results": results}]
                }
            }))
            .expect("an event");
            let ctx = SeatContext {
                names: &names,
                human: Some("bren"),
                site: SeatSite::Seat,
                party: None,
                card: None,
            };
            seat_line(&event, &ctx).expect("a line")
        };
        let cases = [
            (
                "success",
                &[4, 5][..],
                "But it was only an image of Ilsa, and it vanishes. Its die shows 5, enough to draw the blow.",
                "Но это был лишь двойник, и он исчезает. Ему выпало 5, этого хватило.",
            ),
            (
                "failure",
                &[1, 2][..],
                "The images fool nobody this time: their best die shows 2, too low to draw the blow.",
                "Двойники никого не обманули: им выпало самое большее 2, этого мало.",
            ),
            (
                "failure",
                &[1][..],
                "The last image fools nobody this time: its die shows 1, too low to draw the blow.",
                "Последний двойник никого не обманул: ему выпало 1, этого мало.",
            ),
        ];
        for (outcome, results, en, ru) in cases {
            assert_eq!(line(Language::En, outcome, results), en);
            assert_eq!(line(Language::Ru, outcome, results), ru);
        }
    }

    /// The held, stuck and afraid lines (CON-72): a grapple ends as "breaks free" whoever
    /// ended it, Restrained reads as not moving rather than bonds, fear as a verb.
    #[test]
    fn held_stuck_and_afraid_lines_read_as_vera_asked() {
        let line = ru_condition_line;
        assert_eq!(line("condition_added", "grappled"), "Волк в захвате.");
        assert_eq!(
            line("condition_removed", "grappled"),
            "Волк высвобождается."
        );
        assert_eq!(
            line("condition_added", "restrained"),
            "Волк не может сдвинуться с места."
        );
        assert_eq!(
            line("condition_removed", "restrained"),
            "Волк снова может двигаться."
        );
        assert_eq!(line("condition_added", "frightened"), "Волк боится.");
        assert_eq!(
            line("condition_removed", "frightened"),
            "Волк больше не боится."
        );
        assert_eq!(
            crate::words::condition_ru(Condition::Restrained),
            "не может сдвинуться"
        );
        assert_eq!(crate::words::condition_ru(Condition::Frightened), "страх");
    }

    /// The human's own coin line names the other holder as the seat does, never by its handle
    /// ("You give Goblin_7 …" in the phone run of 2026-12-13).
    #[test]
    fn your_coin_line_names_the_other_holder() {
        let event: Event = serde_json::from_value(serde_json::json!({
            "from": "bren", "kind": "ledger", "reason": "trade", "scene": "s3", "seq": 1,
            "text": "bren pays goblin_7 1 gold piece.", "to": "goblin_7",
            "visibility": {"scope": "public"}, "what": {"copper": 100, "kind": "coins"}
        }))
        .expect("a ledger event");
        let names = SeatNames::new(Language::En, Vec::new(), PeopleBook::default());
        let line = your_line(&event, "bren", &names).expect("a line");
        assert!(
            !line.contains("goblin_7") && !line.contains("Goblin_7"),
            "{line}"
        );
        assert_eq!(line, "You give 1 gold piece to goblin 7.");
    }

    #[test]
    fn the_dictionary_reads() {
        assert!(!ru_dictionary().creatures.is_empty());
    }

    #[test]
    fn durations_are_said_in_words() {
        assert_eq!(duration_en(90), "an hour and a half");
        assert_eq!(duration_en(130), "two hours and ten minutes");
        assert_eq!(duration_ru(21, true), "21 минуту");
        assert_eq!(duration_ru(90, false), "полтора часа");
        assert_eq!(duration_ru(800, false), "13 часов и двадцать минут");
    }
}
