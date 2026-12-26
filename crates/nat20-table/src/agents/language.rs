//! The run's language in the agents' prompts (CON-82). The table's code keeps one language for
//! its rules (F08 dropped by Stas, 2026-12-11): the run's language reaches the Narrator and the AI
//! players through their system prompts, here, and the scene files stay English. With no
//! language named, a scene summary once came out in Lithuanian and the narration followed it (run
//! the_silent_mill-2026-12-19T07-10-06-090Z), so an English run names English too.

use indexmap::IndexMap;
use nat20_seat_contract::Language;

use crate::pack::adventure::Adventure;

/// The sentence an English run's prompts carry.
pub const ENGLISH: &str = "The game is played in English: write everything in English, narration, speech, notes and summaries alike.";

/// The sentence a Russian run's prompts carry where an English one carries [`ENGLISH`]; the
/// prompt's `## Language` part says the rest.
pub const RUSSIAN: &str = "The game is played in Russian: write everything in Russian, narration, speech, notes and summaries alike, as the Language part below says.";

/// The sentence of `language` that opens the prompt.
pub fn sentence(language: Language) -> &'static str {
    match language {
        Language::En => ENGLISH,
        Language::Ru => RUSSIAN,
    }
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

/// The line that gives a Russian prompt its `names`; none when there are none.
pub(crate) fn names_line(names: &[String]) -> Option<String> {
    (!names.is_empty()).then(|| {
        format!(
            "Names in Russian: write each as given here, declined as Russian declines it: {}.",
            names.join("; ")
        )
    })
}

/// The Narrator's `## Language` part, empty in English. `names` are the pack's and the world's
/// Russian names, `glossary` the pack's `glossary_ru` (AGT-85).
pub fn dm_part(
    language: Language,
    human: bool,
    names: &[String],
    glossary: &IndexMap<String, String>,
) -> String {
    if language == Language::En {
        return String::new();
    }
    let mut lines = vec![
        "## Language".to_string(),
        String::new(),
        if human {
            "Write everything the table hears in Russian: narration, questions to the human, the closing narration, and your scene summaries and memory. The human may write in Russian or English; read either.".to_string()
        } else {
            "Write everything the table hears in Russian: narration, the closing narration, and your scene summaries and memory.".to_string()
        },
        "The engine's lines, the options and the scene files are in English: tell what they mean in the fiction, in Russian, and never quote them. Tool inputs stay exactly as the tools take them: ids, handles, skills and option ids.".to_string(),
    ];
    if human {
        lines.push(
            "Speak to the human's character with «ты», never «вы»: «вы» is for the whole party."
                .to_string(),
        );
    }
    lines.push("Words: «торговец», never «купец»; «наёмник» or «сопровождающий», never «охранник»; «решать», never «выбрать вариант».".to_string());
    lines.push("The guard reads Russian too: no number, in digits or words, beside a game statistic (КД, класс доспеха, СЛ, хиты, очки здоровья, бонус атаки), and no word in Latin letters: every name, an NPC's turn of phrase included, in Russian letters. An id with an underscore or a digit (goblin_1) may stay as it is.".to_string());
    lines.extend(names_line(names));
    if !glossary.is_empty() {
        let words: Vec<String> = glossary
            .iter()
            .map(|(en, ru)| format!("{en}: {ru}"))
            .collect();
        lines.push(format!(
            "Words in Russian: write these words of the prose as given here: {}.",
            words.join("; ")
        ));
    }
    lines.join("\n")
}

/// An AI player's `## Language` part, empty in English. `voice` is the card's optional `## Voice
/// in Russian` section, which only a Russian prompt carries; `names` are the party's and the known
/// places' Russian names, never an NPC's (Rule 3).
pub fn player_part(language: Language, voice: Option<&str>, names: &[String]) -> String {
    if language == Language::En {
        return String::new();
    }
    let mut part = "## Language\n\nWrite in Russian everything you say, declare, note or summarise, and give your character's name in Russian letters. Answer a hand with SPEAK, BOTH, ACT: or PASS in Latin letters (what follows ACT: in Russian), and a declaration with just PASS, in Latin letters, when you do nothing new. Tool inputs stay exactly as the tools take them: ids, handles and option ids. The engine's lines and your options are in English; read them, and never quote them aloud. The guard reads Russian too: no number beside a game statistic (КД, хиты, очки здоровья), and no word in Latin letters in what you say or declare: every name in Russian letters. Carry your card's voice by meaning, in the words a Russian speaker of your character's background would use: never translate its catchphrases or forms of address word for word, and never leave them in English.".to_string();
    if let Some(line) = names_line(names) {
        part.push(' ');
        part.push_str(&line);
    }
    if let Some(voice) = voice.map(str::trim).filter(|v| !v.is_empty()) {
        part.push_str("\n\nHow your character sounds in Russian, from your card:\n\n");
        part.push_str(voice);
    }
    part
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn english_adds_no_part() {
        assert_eq!(
            dm_part(Language::En, true, &["a: б".into()], &IndexMap::new()),
            ""
        );
        assert_eq!(player_part(Language::En, Some("Тихо."), &[]), "");
        assert_eq!(sentence(Language::En), ENGLISH);
    }

    #[test]
    fn russian_parts_carry_names_glossary_and_voice() {
        let glossary = IndexMap::from([("the reeve".to_string(), "староста".to_string())]);
        let dm = dm_part(Language::Ru, true, &["bren: Брен".into()], &glossary);
        assert!(dm.starts_with("## Language\n"));
        assert!(dm.contains("«ты»"));
        assert!(dm.contains("Names in Russian: write each as given here, declined as Russian declines it: bren: Брен."));
        assert!(dm.contains("the reeve: староста"));
        let alone = dm_part(Language::Ru, false, &[], &IndexMap::new());
        assert!(!alone.contains("«ты»") && !alone.contains("Names in Russian"));
        let player = player_part(Language::Ru, Some("Тихо.\n"), &["maren: Марен".into()]);
        assert!(player.contains("maren: Марен."));
        assert!(player.ends_with("from your card:\n\nТихо."));
    }
}
