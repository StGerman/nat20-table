//! The Narrator's own prompt: which parts of `prompts/dm-rules.md` (how the table works),
//! `prompts/dm.md` (the craft) and `prompts/language.md` this table's Narrator reads, and with what
//! values. A part named `…_human` is for a table with a human, and has its `{{human}}`.

use nat20_api_contract::BestiaryEntry;
use nat20_seat_contract::Language;

use super::dm::{ModelDmConfig, has_endings, ladder};
use super::language;
use super::prompt::{PromptPiece, line, paragraph, sentence};
use crate::pack::adventure::{GOODS_SINCE, PartyMember, StatBlock};
use crate::pack::read::PackText;
use crate::prompts::{PromptName, Prompts};

/// The file of the parts that say how the table works.
const RULES: &str = "dm-rules";

/// The Narrator's prompt: the same for every session of a run.
pub fn dm_prompt(
    prompts: &Prompts,
    pack: &PackText,
    config: &ModelDmConfig,
) -> Result<Vec<PromptPiece>, String> {
    let human = config.human.as_deref();
    let mut prompt = opening(pack, config);
    prompt.extend(how_the_table_works(human));
    prompt.push(paragraph(RULES, "may_hear", &[]));
    prompt.extend(why_woken(human));
    prompt.extend(running_the_adventure(pack, config));
    prompt.push(paragraph(RULES, "be_quick", &[]));
    prompt.extend(craft(prompts, pack, config)?);
    prompt.push(paragraph(RULES, "adventure", &[("text", &pack.text)]));
    if config.living_world {
        prompt.extend(the_road(human));
    }
    Ok(prompt)
}

/// The variant of a part for this table: `<part>_human` with the human's character, or `<part>`.
fn seated(human: Option<&str>, part: &str) -> PromptPiece {
    match human {
        Some(h) => line(RULES, &format!("{part}_human"), &[("human", h)]),
        None => line(RULES, part, &[]),
    }
}

/// Who plays whom: a human and the AI players, the AI players alone, or the AI players with a
/// made hero among them, whom the adventure's "the human" then means.
fn seats(config: &ModelDmConfig) -> PromptPiece {
    let players = config.players.join(", ");
    let players = ("players", players.as_str());
    match (config.human.as_deref(), &config.hero) {
        (Some(h), _) => sentence(RULES, "seats_human", &[("human", h), players]),
        (None, Some((hero, seat))) => {
            let values = [("hero", hero.as_str()), ("seat", seat.as_str()), players];
            sentence(RULES, "seats_hero", &values)
        }
        (None, None) => sentence(RULES, "seats", &[players]),
    }
}

/// The game, who plays whom, their pronouns and oaths, and the run's language.
fn opening(pack: &PackText, config: &ModelDmConfig) -> Vec<PromptPiece> {
    let language = config.language;
    let party = &pack.adventure.party;
    let mut opening = vec![
        paragraph(RULES, "opening", &[("title", &pack.adventure.title)]),
        seats(config),
    ];
    opening.extend(pronouns(party));
    opening.extend(party.iter().filter_map(|p| oath(p, language)));
    opening.push(language::sentence(language));
    opening
}

/// The party's pronouns, where the pack gives them.
fn pronouns(party: &[PartyMember]) -> Option<PromptPiece> {
    let named: Vec<String> = party
        .iter()
        .filter_map(|p| {
            let pronouns = p.pronouns.as_deref().filter(|s| !s.is_empty())?;
            Some(format!("{} {pronouns}", p.handle))
        })
        .collect();
    let who = named.join(", ");
    (!named.is_empty()).then(|| sentence(RULES, "pronouns", &[("who", &who)]))
}

/// What a character has sworn, in the words on their card in the run's language; none when they
/// have sworn nothing (AGT-188, decision 0151). The words alone: the name of a rules oath would
/// bring its own meaning with it.
fn oath(member: &PartyMember, language: Language) -> Option<PromptPiece> {
    let russian = member
        .oath_ru
        .as_deref()
        .filter(|_| language == Language::Ru);
    let words = russian.or(member.oath.as_deref())?;
    let part = match language {
        Language::Ru => "sworn_ru",
        Language::En => "sworn",
    };
    let values = [("who", member.handle.as_str()), ("words", words)];
    Some(sentence(RULES, part, &values))
}

/// The engine, the tools and whom narration speaks to.
fn how_the_table_works(human: Option<&str>) -> Vec<PromptPiece> {
    let mut how = vec![
        paragraph(RULES, "how", &[]),
        seated(human, "standing"),
        line(RULES, "tools_only", &[]),
        seated(human, "heard"),
        line(RULES, "players_words", &[]),
    ];
    how.extend(human.map(|_| seated(human, "you")));
    how
}

/// Each wake's message and what it asks for.
fn why_woken(human: Option<&str>) -> Vec<PromptPiece> {
    let mut woken = vec![
        paragraph(RULES, "woken", &[]),
        seated(human, "table_turn"),
        line(RULES, "narrate_events", &[]),
    ];
    woken.extend(human.map(|_| seated(human, "surrender_words")));
    woken.push(line(RULES, "endings_of_wakes", &[]));
    woken
}

/// Moving the adventure along: checks, fights, scenes and goods.
fn running_the_adventure(pack: &PackText, config: &ModelDmConfig) -> Vec<PromptPiece> {
    let human = config.human.as_deref();
    let party: Vec<&str> = human
        .into_iter()
        .chain(config.players.iter().map(String::as_str))
        .collect();
    let mut running = vec![
        paragraph(RULES, "running", &[("ladder", &ladder())]),
        seated(human, "before_fight"),
        seated(human, "sparing"),
        seated(human, "fire"),
        seated(human, "captives"),
        seated(human, "surrender"),
        // On the road the journey loads the scenes, and the DM has no scene or ending tool (AGT-80).
        if config.living_world {
            line(RULES, "scenes_road", &[])
        } else {
            line(RULES, "scenes", &[("party", &party.join(", "))])
        },
        line(RULES, "memory", &[]),
    ];
    running.extend(unplanned(&pack.adventure.stat_blocks, &config.bestiary));
    running.extend([
        line(RULES, "goods", &[]),
        // How a character's words about a thing of theirs become the engine's deed (CON-117): the
        // rows' buttons send such words, and nobody has to remember what is on the sheet.
        seated(human, "things"),
    ]);
    if pack.adventure.format_version >= GOODS_SINCE {
        running.push(line(RULES, "theft", &[]));
    }
    if !pack.text_scenes.is_empty() {
        let ids: Vec<&str> = pack.text_scenes.keys().map(String::as_str).collect();
        running.push(line(RULES, "text_scenes", &[("scenes", &ids.join(", "))]));
    }
    // How the DM closes a scene on a written ending (API-79, MAP-71).
    if has_endings(pack) {
        running.push(line(RULES, "endings", &[]));
    }
    running
}

/// What the adventure didn't plan for: the creatures of its own list, and the engine's bestiary
/// (rules B1 and B3 of `docs/design/trust-the-narrator-design.md`).
fn unplanned(creatures: &[StatBlock], bestiary: &[BestiaryEntry]) -> Vec<PromptPiece> {
    let mut pieces = vec![line(RULES, "unplanned", &[])];
    if !creatures.is_empty() {
        let list: Vec<String> = creatures
            .iter()
            .map(|c| format!("{} ({})", c.id, c.name.as_deref().unwrap_or(&c.monster)))
            .collect();
        pieces.push(line(RULES, "creatures", &[("creatures", &list.join(", "))]));
    }
    if !bestiary.is_empty() {
        pieces.push(line(
            RULES,
            "bestiary",
            &[("bestiary", &by_rating(bestiary))],
        ));
    }
    pieces
}

/// `0: cat, rat; 1/4: wolf`, in the order the engine lists them, the weakest first.
fn by_rating(bestiary: &[BestiaryEntry]) -> String {
    let ratings = bestiary.chunk_by(|a, b| a.challenge_rating == b.challenge_rating);
    let of = |same: &[BestiaryEntry]| {
        let ids: Vec<&str> = same.iter().map(|b| b.monster.as_str()).collect();
        format!("{}: {}", same[0].challenge_rating, ids.join(", "))
    };
    ratings.map(of).collect::<Vec<_>>().join("; ")
}

/// The craft the DM narrates by (D10): every part of the `dm` prompt but `model`, in file order,
/// then the model's own notes and the language.
fn craft(
    prompts: &Prompts,
    pack: &PackText,
    config: &ModelDmConfig,
) -> Result<Vec<PromptPiece>, String> {
    let dm = PromptName::Dm.as_str();
    let mut craft = vec![paragraph(RULES, "craft", &[])];
    for name in prompts.part_names(PromptName::Dm)? {
        if name != "model" {
            craft.push(paragraph(RULES, "craft_part", &[("name", &name)]));
            craft.push(paragraph(dm, &name, &[]));
        }
    }
    craft.push(paragraph(dm, "model", &[]));
    let names: Vec<String> = language::russian_names(&pack.adventure, true)
        .into_iter()
        .chain(pack.place_names.iter().cloned())
        .collect();
    craft.extend(language::dm_part(
        config.language,
        config.human.is_some(),
        &names,
        &pack.adventure.glossary_ru,
    ));
    Ok(craft)
}

/// How the DM runs the road (M9, AGT-80), and story-space (Milestone 11, AGT-89): the rules that
/// make every scene and card a problem the party acts on. Generic: no pack's places, cards or
/// contract are named here; get_state shows the world.
fn the_road(human: Option<&str>) -> [PromptPiece; 7] {
    [
        paragraph(RULES, "road", &[]),
        line(RULES, "road_own_words", &[]),
        sentence("briefing", "own_move_rule", &[]),
        line(RULES, "road_nights", &[]),
        paragraph(RULES, "story_space", &[]),
        seated(human, "story_put"),
        line(RULES, "story_rules", &[]),
    ]
}
