//! Foes that stop fighting on the Narrator's word (AGT-222; design `trust-the-narrator-design.md`
//! §4.2, decision 0182): one gives up or runs while the rest fight on, or both sides come to
//! terms. The human has the last word on a surrender and on a deal they did not ask for
//! themselves; a foe that runs asks nobody.

use nat20_api_contract::StandDownWhy;

use super::*;

/// What an offer to the human is of, and so what their yes does.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terms {
    /// The surrender the scene wrote, which the engine shows as available: it ends the fight.
    #[default]
    Written,
    /// These foes give up, and the rest fight on.
    Yield(StandDownWhy),
    /// Both sides stop.
    Deal(StandDownWhy),
}

impl Terms {
    /// The engine command a yes to an offer for `handles` sends.
    pub fn command(&self, handles: &[Handle]) -> Value {
        match self {
            Self::Written => json!({"cmd": "end_combat", "reason": "surrender"}),
            Self::Yield(why) => {
                json!({"cmd": "stand_down", "handles": handles, "how": "yield", "why": why})
            }
            Self::Deal(why) => json!({"cmd": "end_combat", "reason": "truce", "why": why}),
        }
    }

    /// What an offer is of, in the log's words and the Narrator's, before the foes' names.
    pub fn named(&self) -> &'static str {
        match self {
            Self::Deal(_) => "terms with",
            _ => "the surrender of",
        }
    }

    /// Whether two offers are of the same kind, for whatever reason each is made.
    fn same_kind(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

/// Why foes stop, as the Narrator's tool gives it: a check that succeeded, or what they wanted and
/// got.
pub fn why_of(roll_id: Option<&str>, wanted: Option<&str>) -> Result<StandDownWhy, &'static str> {
    match (roll_id, wanted) {
        (Some(id), None) => Ok(StandDownWhy::Roll {
            roll_id: serde_json::from_value(json!(id))
                .map_err(|_| "roll_id is an id such as r12")?,
        }),
        (None, Some(text)) => Ok(StandDownWhy::Wanted { text: text.into() }),
        _ => Err("say why, one way: roll_id, or wanted"),
    }
}

impl DmTools {
    /// Foes leave a fight that goes on: they give up, which the human may have to grant, or run.
    /// `asked` says that the human asked for it in words.
    pub async fn stand_down(
        &self,
        handles: &[String],
        runs: bool,
        why: StandDownWhy,
        asked: bool,
    ) -> Outcome {
        for handle in handles {
            if let Some(missing) = self.in_scene(handle).await? {
                return Ok(missing);
            }
        }
        let handles: Vec<Handle> = handles.iter().map(|h| Handle(h.clone())).collect();
        if runs {
            // Nothing changes under the eyes of somebody who is deciding.
            if self.game.with(|s| s.surrender.is_some()) {
                return Ok(self.offer_waits());
            }
            let cmd = json!({"cmd": "stand_down", "handles": handles, "how": "run", "why": why});
            let list = names_of(&handles);
            let said = format!(
                "{list} will run on their next turn, and the blows that gives an opening for are struck; fled says when they are gone"
            );
            return self.send(cmd, |_| said).await;
        }
        self.settle(Terms::Yield(why), handles, asked).await
    }

    /// Both sides stop: everybody still fighting lays off, on terms the human may have to grant.
    pub async fn come_to_terms(&self, why: StandDownWhy, asked: bool) -> Outcome {
        self.settle(Terms::Deal(why), Vec::new(), asked).await
    }

    /// Carries `terms` out when they are already the human's word or the Narrator's to decide, and
    /// offers them to the human otherwise.
    async fn settle(&self, terms: Terms, handles: Vec<Handle>, asked: bool) -> Outcome {
        if self.game.with(|s| s.exhausted("dm")) {
            return Ok(spent());
        }
        if let Some(open) = self.game.with(|s| s.surrender.clone()) {
            // Their yes in words is to what was offered: to all of it, and to nothing else.
            let all = open.handles.iter().all(|h| handles.contains(h))
                && handles.iter().all(|h| open.handles.contains(h));
            if open.words && open.terms.same_kind(&terms) {
                if handles.is_empty() || all {
                    return self.take(&open.terms, &open.handles).await;
                }
                return Ok(not_now(&format!(
                    "the offer was {} {}; on a yes, call it for all of them",
                    open.terms.named(),
                    names_of(&open.handles)
                )));
            }
            return Ok(self.offer_waits());
        }
        let Some(state) = self.dm_state_value().await? else {
            return Ok(not_now("the scene can't be read"));
        };
        let standing = foes_standing(&state);
        if standing.is_empty() {
            return Ok(not_now("no foe is fighting"));
        }
        let handles = if handles.is_empty() {
            standing.clone()
        } else {
            handles
        };
        // Whoever can't stop is refused before the human is asked about them.
        if let Some(other) = handles.iter().find(|h| !standing.contains(h)) {
            self.game
                .with(|s| s.retry("dm", &format!("dm: {} can't stand down", other.0)));
            return Ok(ToolOutcome::refused(
                true,
                &format!(
                    "{} is no foe on its feet in this fight. Those who are: {}",
                    other.0,
                    names_of(&standing)
                ),
            ));
        }
        let Some(human) = self.human() else {
            return self.take(&terms, &handles).await;
        };
        if asked || human_down(&state, &human.0) || self.won_by(&terms, &human) {
            return self.take(&terms, &handles).await;
        }
        let rest = handles.len() < standing.len();
        Ok(self.offer(terms, handles, rest, &human))
    }

    fn offer_waits(&self) -> ToolOutcome {
        not_now(&format!(
            "your offer waits on {}'s answer",
            self.human_name()
        ))
    }

    /// Whether the reason for `terms` is a check the human's character made: then they asked.
    fn won_by(&self, terms: &Terms, human: &Handle) -> bool {
        let (Terms::Yield(why) | Terms::Deal(why)) = terms else {
            return false;
        };
        let StandDownWhy::Roll { roll_id } = why else {
            return false;
        };
        self.with(|d| d.won.get(&roll_id.0) == Some(human))
    }

    async fn take(&self, terms: &Terms, handles: &[Handle]) -> Outcome {
        let said = match terms {
            Terms::Yield(_) => format!("{} gave up", names_of(handles)),
            _ => "the fight ended on the terms agreed".into(),
        };
        let taken = self.send(terms.command(handles), |_| said).await?;
        if taken.ok {
            self.game.with(|s| s.surrender = None);
        }
        Ok(taken)
    }

    fn offer(&self, terms: Terms, handles: Vec<Handle>, rest: bool, human: &Handle) -> ToolOutcome {
        let line = format!(
            "the DM offers {} {} {}",
            human.0,
            terms.named(),
            names_of(&handles)
        );
        self.game.with(|s| {
            s.surrender = Some(Surrender {
                handles,
                words: false,
                terms,
                rest,
            });
            s.log(RecordKind::System, &line, "dm", About::default());
        });
        ToolOutcome::ok(&format!(
            "offered; {} answers before anything else happens. If they haven't heard what the foes offer, narrate it now",
            human.0
        ))
    }
}

fn names_of(handles: &[Handle]) -> String {
    let names: Vec<&str> = handles.iter().map(|h| h.0.as_str()).collect();
    names.join(", ")
}

/// The foes on their feet, while a fight runs.
fn foes_standing(state: &Value) -> Vec<Handle> {
    if state["mode"] != "combat" {
        return Vec::new();
    }
    let order: Vec<&str> = items(&state["initiative"]).map(str_of).collect();
    creatures(state)
        .filter(|c| c["side"] == "hostile" && c["life_state"] == "conscious")
        .map(|c| str_of(&c["handle"]))
        .filter(|h| order.contains(h))
        .map(|h| Handle(h.to_owned()))
        .collect()
}
