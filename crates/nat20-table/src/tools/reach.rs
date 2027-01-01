//! What a creature does with its hands at something near: pick a thing up, search a body, take
//! from it. The engine serves each within 5 feet; whoever stands farther walks up first, in the
//! same call (AGT-218). In Stas's game of 2027-01-01 the Narrator walked and searched body by
//! body, and both times «Обыскиваю павших» ran it out of time or of retries.

use super::*;

/// The refusal that means "walk up first".
const OUT_OF_RANGE: &str = "out_of_range";

/// What may be wrong with one body of several: it still stands, or there is no way to it. It is
/// told as it is and costs the Narrator no retry, so the others are searched all the same.
const ONE_OF_SEVERAL: &[&str] = &["not_fallen", "invalid_target", "no_path"];

impl DmTools {
    /// Out of combat: a creature picks up an item lying in the scene (protocol §4.19).
    pub async fn pick_up(&self, actor: &str, item: &str) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let cmd = json!({"cmd": "pick_up", "actor": actor, "item": item});
        let ok = |_: &Response| format!("{actor} holds it now; it is on their sheet");
        let near = send(
            &self.game,
            "dm",
            cmd.clone(),
            ok,
            None,
            Some(&[OUT_OF_RANGE]),
        )
        .await?;
        if !out_of_range(&near) {
            return Ok(near);
        }
        let state = self.dm_state_value().await?.unwrap_or_default();
        let lies = items(&state["ground_items"])
            .find(|i| i["handle"] == item)
            .map(|i| json!({"kind": "point", "point": i["position_ft"]}));
        if let Some(to) = lies {
            let walked = self.walk_up(actor, &to, &[]).await?;
            if !walked.ok {
                return Ok(walked);
            }
        }
        self.send(cmd, ok).await
    }

    /// Out of combat: what each of `from`, fallen or surrendered, carries, named to the whole
    /// table (rule T2). One who can't be searched stops nobody else's search.
    pub async fn search(&self, actor: &str, from: &[String]) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let body = match from {
            [] => return Ok(plain_refusal("name in from whom they search")),
            [body] => return self.search_one(actor, body, &[]).await,
            several => several,
        };
        let here = self.scene_handles().await?;
        let mut told = Vec::new();
        for body in body {
            let searched = if here.contains(body) {
                self.search_one(actor, body, ONE_OF_SEVERAL).await?
            } else {
                plain_refusal("nobody of that name is in the scene")
            };
            told.push(if searched.ok {
                searched.text
            } else {
                format!("{body} was not searched: {}", searched.text)
            });
        }
        Ok(ToolOutcome::ok(&told.join("\n")))
    }

    /// One body of a search; `excused` are the refusals that cost no retry.
    async fn search_one(&self, actor: &str, body: &str, excused: &[&str]) -> Outcome {
        let cmd = json!({"cmd": "search", "actor": actor, "from": body});
        let found = |r: &Response| {
            let lines: Vec<String> = r.events.iter().map(told_line).collect();
            format!(
                "{}. There is nothing else on them",
                lines.join("\n").trim_end_matches('.')
            )
        };
        self.beside(actor, body, cmd, found, excused).await
    }

    /// Out of combat: takes what is named, or everything, from a fallen or surrendered creature.
    pub async fn loot(&self, actor: &str, from: &str, what: Option<&Value>) -> Outcome {
        if let Some(missing) = self.in_scene(actor).await? {
            return Ok(missing);
        }
        let mut cmd = json!({"cmd": "loot", "actor": actor, "from": from});
        if let Some(what) = what {
            cmd["what"] = what.clone();
        }
        let ok = |_: &Response| "taken; what moved is in the events".into();
        self.beside(actor, from, cmd, ok, &[]).await
    }

    /// `cmd`, which `actor` does within 5 feet of `other`: at once, or after walking up to them.
    async fn beside(
        &self,
        actor: &str,
        other: &str,
        cmd: Value,
        ok_text: impl Fn(&Response) -> String + Send + Copy,
        excused: &[&str],
    ) -> Outcome {
        let at_hand = [excused, &[OUT_OF_RANGE]].concat();
        let near = send(&self.game, "dm", cmd.clone(), ok_text, None, Some(&at_hand)).await?;
        if !out_of_range(&near) {
            return Ok(near);
        }
        let to = json!({"kind": "creature", "handle": other});
        let walked = self.walk_up(actor, &to, excused).await?;
        if !walked.ok {
            return Ok(walked);
        }
        send(&self.game, "dm", cmd, ok_text, None, Some(excused)).await
    }

    /// Walks `actor` up to what they reach for, as [`Self::move_to`] does out of a fight.
    async fn walk_up(&self, actor: &str, to: &Value, excused: &[&str]) -> Outcome {
        let cmd = json!({"cmd": "move", "actor": actor, "to": to});
        let guard: SendGuard<'_> = Box::pin(self.one_quick_deed(actor, Some(to)));
        let moved = |_: &Response| "moved".into();
        send(&self.game, "dm", cmd, moved, Some(guard), Some(excused)).await
    }
}

/// Whether the engine refused `outcome` for the distance.
fn out_of_range(outcome: &ToolOutcome) -> bool {
    !outcome.ok
        && outcome
            .data
            .as_ref()
            .is_some_and(|d| d["reason"] == OUT_OF_RANGE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::GameEngine;
    use crate::state::TableOptions;
    use std::path::Path;

    /// `cmd` straight to the engine, which must serve it.
    async fn engine(dm: &DmTools, cmd: Value) -> Response {
        let request = command(cmd.clone()).expect("a command");
        let response = dm.game.engine.request("dm", request).await.expect("sent");
        assert!(response.ok, "{cmd}: {:?}", response.error);
        response
    }

    /// Two rats die a room apart while Bren stands aside: one call searches both bodies, with the
    /// walks between them, and costs the Narrator no retry (AGT-218).
    #[tokio::test]
    async fn one_call_searches_every_body_however_far() {
        let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nat20-api-server/data");
        let server = GameEngine::start("bodies", &pack, Some(1))
            .await
            .expect("the engine");
        let (game, _emits) = GameState::new(TableOptions::new(Arc::new(server), None, Vec::new()));
        let dm = DmTools::new(game, None);
        dm.start_wake();
        assert!(dm.load_scene("ground_yard", None).await.expect("loaded").ok);
        let rats = ["rat_a".to_string(), "rat_b".to_string()];
        for (rat, ogre, x) in [(&rats[0], "ogre_a", 40.0), (&rats[1], "ogre_b", -40.0)] {
            for (monster, handle, side, off) in [
                ("giant_rat", rat.as_str(), "hostile", 0.0),
                ("ogre", ogre, "party", 10.0),
            ] {
                let at =
                    json!({"kind": "point", "point": {"x_ft": x + off, "y_ft": 40.0, "z_ft": 0.0}});
                engine(
                    &dm,
                    json!({"cmd": "place_creature", "monster": monster, "handle": handle,
                    "side": side, "at": at}),
                )
                .await;
            }
        }
        let mut last = engine(
            &dm,
            json!({"cmd": "start_fight",
            "participants": [rats[0], rats[1], "ogre_a", "ogre_b"]}),
        )
        .await;
        for _ in 0..60 {
            let cmd = match value(&last.awaiting) {
                a if a["kind"] == "action" => json!({"cmd": "end_turn", "actor": a["actor"],
                    "prompt_id": a["prompt_id"]}),
                a if a["kind"] == "reaction" => json!({"cmd": "react", "choice": null,
                    "actor": a["actor"], "prompt_id": a["prompt_id"]}),
                _ => break,
            };
            last = engine(&dm, cmd).await;
        }
        dm.game.with(|s| s.observe(&last));
        let done = dm.search("bren", &rats).await.expect("answered");
        assert!(done.ok, "{}", done.text);
        for rat in &rats {
            assert!(
                done.text
                    .contains(&format!("bren searches {rat} and finds nothing")),
                "{}",
                done.text
            );
        }
        // One who still stands is named as not searched, and the other's answer comes all the same.
        // Three of them would have spent every retry before the rat's turn came.
        let mixed = ["goblin", "goblin", "maren", "nobody", "rat_a"].map(String::from);
        let done = dm.search("bren", &mixed).await.expect("answered");
        assert!(done.ok, "{}", done.text);
        assert!(
            done.text.contains("goblin was not searched"),
            "{}",
            done.text
        );
        assert!(done.text.contains("bren searches rat_a"), "{}", done.text);
    }
}
