//! The run's language in the agents' prompts (CON-82). The table's code keeps one language for
//! its rules (F08 dropped by Stas, 2026-12-11): the run's language reaches the Narrator and the AI
//! players through their system prompts, here, and the scene files stay English. With no
//! language named, a scene summary once came out in Lithuanian and the narration followed it (run
//! the_silent_mill-2026-12-19T07-10-06-090Z), so an English run names English too.

use indexmap::IndexMap;
use nat20_seat_contract::Language;

use super::prompt::{self, PromptPiece, line, paragraph};
use crate::pack::adventure::Adventure;

const FILE: &str = "language";

/// The sentence of the prompt's opening that names the run's language; in a Russian run the
/// prompt's `## Language` part says the rest.
pub fn sentence(language: Language) -> PromptPiece {
    let part = match language {
        Language::En => "english",
        Language::Ru => "russian",
    };
    prompt::sentence(FILE, part, &[])
}

/// The declined forms of a party member's Russian name among its `names` (AGT-85: Maren wrote
/// «Брентом» for «Бреном»), as " (Брена, Брену, Бреном)": the forms that share the name's stem, so
/// another spelling («Ильса» beside «Ильза») is never offered as a case of it.
fn declined(name: &str, names: &[String]) -> String {
    // One vowel comes off the end, as TS's `[аяоеёыиуюй]$` takes one.
    let stem = match name.chars().last() {
        Some(c) if "аяоеёыиуюй".contains(c) => &name[..name.len() - c.len_utf8()],
        _ => name,
    };
    let forms: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|form| {
            *form != name
                && form.starts_with(stem)
                && form.chars().all(|c| matches!(c, 'А'..='я' | 'Ё' | 'ё'))
        })
        .collect();
    if forms.is_empty() {
        String::new()
    } else {
        format!(" ({})", forms.join(", "))
    }
}

/// The pack's one Russian name per party member, `handle: name (forms)`, and with `npcs` per
/// NPC, `id: name` (AGT-38). NPCs are scenario data, so only the Narrator's prompt gets them
/// (Rule 3).
pub fn russian_names(adventure: &Adventure, npcs: bool) -> Vec<String> {
    let party = adventure.party.iter().filter_map(|p| {
        let ru = p.name_ru.as_deref().filter(|r| !r.is_empty())?;
        let forms = declined(ru, p.names.as_deref().unwrap_or_default());
        Some(format!("{}: {ru}{forms}", p.handle))
    });
    let people = adventure.npcs.iter().filter(|_| npcs).filter_map(|n| {
        let ru = n.name_ru.as_deref().filter(|r| !r.is_empty())?;
        Some(format!("{}: {ru}", n.id))
    });
    party.chain(people).collect()
}

/// The names as the prompt lists them, when there are any.
fn listed(names: &[String]) -> Option<String> {
    (!names.is_empty()).then(|| names.join("; "))
}

/// The Narrator's `## Language` part, none in English. `names` are the pack's and the world's
/// Russian names, `glossary` the pack's `glossary_ru` (AGT-85).
pub fn dm_part(
    language: Language,
    human: bool,
    names: &[String],
    glossary: &IndexMap<String, String>,
) -> Vec<PromptPiece> {
    if language == Language::En {
        return Vec::new();
    }
    let mut part = vec![
        paragraph(FILE, if human { "dm_human" } else { "dm" }, &[]),
        line(FILE, "dm_engine", &[]),
    ];
    if human {
        part.push(line(FILE, "dm_address_human", &[]));
    }
    part.push(line(FILE, "dm_words", &[]));
    part.extend(listed(names).map(|names| line(FILE, "names", &[("names", &names)])));
    let words: Vec<String> = glossary
        .iter()
        .map(|(en, ru)| format!("{en}: {ru}"))
        .collect();
    part.extend(listed(&words).map(|words| line(FILE, "glossary", &[("words", &words)])));
    part
}

/// An AI player's `## Language` part, none in English. `voice` is the card's optional `## Voice
/// in Russian` section, which only a Russian prompt carries; `names` are the party's and the known
/// places' Russian names, never an NPC's (Rule 3).
pub fn player_part(language: Language, voice: Option<&str>, names: &[String]) -> Vec<PromptPiece> {
    if language == Language::En {
        return Vec::new();
    }
    let mut part = vec![paragraph(FILE, "player", &[])];
    let names = listed(names);
    part.extend(names.map(|names| prompt::sentence(FILE, "names", &[("names", &names)])));
    let voice = voice.map(str::trim).filter(|v| !v.is_empty());
    part.extend(voice.map(|voice| paragraph(FILE, "player_voice", &[("voice", voice)])));
    part
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompts::{Prompts, prompts_dir};

    #[test]
    fn declined_forms_share_the_stem() {
        let names: Vec<String> = ["Bren", "Брен", "Брена", "Брену", "Бреном", "Бренн"]
            .map(String::from)
            .into();
        assert_eq!(declined("Брен", &names), " (Брена, Брену, Бреном, Бренн)");
        let ilsa: Vec<String> = ["Ильза", "Ильзы", "Ильсе"].map(String::from).into();
        assert_eq!(declined("Ильза", &ilsa), " (Ильзы)");
        assert_eq!(declined("Марен", &[]), "");
    }

    fn written(pieces: &[PromptPiece]) -> String {
        let prompts = Prompts::from_files(&prompts_dir()).expect("the prompt files");
        prompts.write(pieces).expect("the part")
    }

    #[test]
    fn english_adds_no_part() {
        let names = ["a: б".to_string()];
        assert!(dm_part(Language::En, true, &names, &IndexMap::new()).is_empty());
        assert!(player_part(Language::En, Some("Тихо."), &[]).is_empty());
        assert!(written(&[sentence(Language::En)]).contains("in English"));
    }

    #[test]
    fn russian_parts_carry_names_glossary_and_voice() {
        let glossary = IndexMap::from([("the reeve".to_string(), "староста".to_string())]);
        let names = ["bren: Брен".to_string()];
        let dm = written(&dm_part(Language::Ru, true, &names, &glossary));
        assert!(dm.starts_with("## Language\n"));
        assert!(dm.contains("«ты»"));
        assert!(dm.contains("Names in Russian: write each as given here, declined as Russian declines it: bren: Брен."));
        assert!(dm.contains("the reeve: староста"));
        let alone = written(&dm_part(Language::Ru, false, &[], &IndexMap::new()));
        assert!(!alone.contains("«ты»") && !alone.contains("Names in Russian"));
        let names = ["maren: Марен".to_string()];
        let player = written(&player_part(Language::Ru, Some("Тихо.\n"), &names));
        assert!(player.contains("maren: Марен."));
        assert!(player.ends_with("from your card:\n\nТихо."));
    }
}
