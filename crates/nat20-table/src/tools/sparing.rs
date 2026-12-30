//! Whom the human means to leave alive (design `what-never-worked-design.md`, rules K4 and K5,
//! decision 0177): said once in words, it holds for every blow of theirs at that foe, a tapped one
//! too, until they say otherwise, the fight ends or the scene changes.

use super::*;

/// The human's wishes to spare.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Spares {
    /// The foes who are to live.
    wished: HashSet<Handle>,
    /// Those of them the human was told of a blow that can't be held back.
    warned: HashSet<Handle>,
    /// The last reaction the human was told can't be held back, by its prompt: the prompt does
    /// not say whom it strikes.
    warned_reaction: Option<String>,
}

impl Spares {
    /// `foe` is to live, or is not any more.
    pub fn wish(&mut self, foe: &Handle, alive: bool) {
        if alive {
            self.wished.insert(foe.clone());
        } else {
            self.wished.remove(foe);
        }
        self.warned.remove(foe);
    }

    /// The fight is over, or another scene is played: nothing is wished any more.
    pub fn clear(&mut self) {
        *self = Spares::default();
    }

    /// `command`, with the wish on it when it is an option of the human's at somebody they mean to
    /// leave alive. A wish that comes on the command itself is kept from now on. A reaction takes
    /// every wish: the engine knows whom it strikes.
    pub(super) fn on(&mut self, mut command: Value, human: Option<&Handle>) -> Value {
        if human.is_none_or(|h| command["actor"] != h.0.as_str()) {
            return command;
        }
        if command["cmd"] == "react" && !command["choice"].is_null() {
            let mut wished: Vec<&str> = self.wished.iter().map(|h| &h.0[..]).collect();
            wished.sort_unstable();
            command["spare"] = json!(wished);
            return command;
        }
        if command["cmd"] != "submit" {
            return command;
        }
        let targets = targets(&command);
        if command["spare"] == true {
            self.wished.extend(targets);
        } else if targets.iter().any(|t| self.wished.contains(t)) {
            command["spare"] = json!(true);
        }
        command
    }

    /// `command` can't leave its targets alive. True when they were not all told of before: the
    /// refusal is said, once for each foe, and once for a reaction.
    pub(super) fn cannot(&mut self, command: &Value) -> bool {
        if command["cmd"] == "react" {
            let prompt = command["prompt_id"].as_str().map(String::from);
            let news = self.warned_reaction != prompt;
            self.warned_reaction = prompt;
            return news;
        }
        let before = self.warned.len();
        self.warned.extend(targets(command));
        self.warned.len() > before
    }
}

/// `command` with no word on whom it spares, asked for a second time.
pub(super) fn without(mut command: Value) -> Value {
    if let Some(fields) = command.as_object_mut() {
        fields.remove("spare");
    }
    command
}

/// Whom a `submit` is aimed at.
fn targets(command: &Value) -> Vec<Handle> {
    strs(&command["targets"])
        .into_iter()
        .map(|t| Handle(t.into()))
        .collect()
}
