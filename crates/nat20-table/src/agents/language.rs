//! The language the agents write the table's prose in (TS `agents/language.ts`, `--lang`, decision
//! 0038). English is the default and adds nothing to a prompt. Only what a model writes changes:
//! the engine's lines, the option names and the seat's own words stay English, and tool inputs
//! stay the ids the tools take.

use indexmap::IndexMap;
use nat20_seat_contract::Language;

/// The DM's language section, or nothing for English (TS `dmLanguage`). `glossary` is the pack's
/// `glossary_ru` (AGT-85): English words of the prose and the Russian a run writes for them.
pub fn dm_language(
    language: Language,
    human: bool,
    names: &[String],
    glossary: &IndexMap<String, String>,
) -> Vec<String> {
    if language == Language::En {
        return Vec::new();
    }
    let mut out = vec![
        "## Language".to_string(),
        String::new(),
        if human {
            "Write everything the table hears in Russian: narration, questions to the human, the closing narration, and your scene summaries and memory. The human may write in Russian or English; read either."
        } else {
            "Write everything the table hears in Russian: narration, the closing narration, and your scene summaries and memory."
        }
        .to_string(),
        "The engine's lines, the options and the scene files are in English: tell what they mean in the fiction, in Russian, and never quote them. Tool inputs stay exactly as the tools take them: ids, handles, skills and option ids.".to_string(),
    ];
    if human {
        out.push(
            "Speak to the human's character with «ты», never «вы»: «вы» is for the whole party."
                .into(),
        );
    }
    out.push("Words: «торговец», never «купец»; «наёмник» or «сопровождающий», never «охранник»; «решать», never «выбрать вариант».".into());
    out.push("The guard reads Russian too: no number, in digits or words, beside a game statistic (КД, класс доспеха, СЛ, хиты, очки здоровья, бонус атаки), and no word in Latin letters: every name, an NPC's turn of phrase included, in Russian letters. An id with an underscore or a digit (goblin_1) may stay as it is.".into());
    out.extend(russian_name_line(names));
    if !glossary.is_empty() {
        let words: Vec<String> = glossary
            .iter()
            .map(|(en, ru)| format!("{en}: {ru}"))
            .collect();
        out.push(format!(
            "Words in Russian: write these words of the prose as given here: {}.",
            words.join("; ")
        ));
    }
    out.push(String::new());
    out
}

/// An AI player's language section, or nothing for English (TS `playerLanguage`). `voice` is the
/// card's optional `## Voice in Russian` section, which only a Russian prompt carries.
pub fn player_language(language: Language, voice: Option<&str>, names: &[String]) -> String {
    if language == Language::En {
        return String::new();
    }
    let named: String = russian_name_line(names)
        .into_iter()
        .map(|line| format!(" {line}"))
        .collect();
    let own = match voice {
        Some(v) if !v.is_empty() => {
            format!("\n\nHow your character sounds in Russian, from your card:\n\n{v}")
        }
        _ => String::new(),
    };
    format!(
        "\n\nLanguage: write in Russian everything you say, declare, note or summarise, and give your character's name in Russian letters. Answer a hand with SPEAK, BOTH, ACT: or PASS in Latin letters (what follows ACT: in Russian), and a declaration with just PASS, in Latin letters, when you do nothing new. Tool inputs stay exactly as the tools take them: ids, handles and option ids. The engine's lines and your options are in English; read them, and never quote them aloud. The guard reads Russian too: no number beside a game statistic (КД, хиты, очки здоровья), and no word in Latin letters in what you say or declare: every name in Russian letters. Carry your card's voice by meaning, in the words a Russian speaker of your character's background would use: never translate its catchphrases or forms of address word for word, and never leave them in English.{named}{own}"
    )
}

/// The party's and the NPCs' one Russian name each (AGT-38), so every agent writes the same form.
fn russian_name_line(names: &[String]) -> Vec<String> {
    if names.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "Names in Russian: write each as given here, declined as Russian declines it: {}.",
            names.join("; ")
        )]
    }
}
