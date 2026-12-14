---
type: Task
id: CON-72
title: "The held, afraid and charmed lines in the Rust table's words, read by Vera"
pri: P2
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done (design §10, §16 item 4): the Escape option labels, the refusals for a Frightened move and a Charmed strike, and "no longer held" in place of "вырывается из захвата", in the Rust table's words, rewritten on Vera's and Zoya's notes (the imperfective, a refusal names who stopped it, the list does not offer what the engine refuses, a word for jaws other than «в путах»), with Vera's new answer quoted in the PR.

Lowest layer (decision 0080): a person: Vera's read; and a table test with no model for each line's trigger.

## Status

done 2026-12-14. The Rust table's words (`crates/nat20-table/src/`): a grapple ends as «… высвобождается.»; Restrained reads «не может сдвинуться с места» / «снова может двигаться» (panel «не может сдвинуться»); Frightened reads «боится» / «больше не боится» (panel «страх» kept). The Escape option is «Попробовать вырваться: силой» / «…: ловкостью» with a Russian summary, and the variant whose skill has the higher bonus on the hero's own sheet gets « (тебе это лучше удаётся)» / " (you do this better)", neither on a tie. A Frightened hero's refused walk says «Страх не пускает ближе: там {source}.» / "Fear won't let you closer: {source} is there."; a Charmed hero's refused blow at its charmer says «Рука не поднимается на того, кто тебя очаровал: {source}.» / "Your hand won't rise against the one who charmed you: {source}.", both from the sheet's `condition_sources` (CON-71). The engine's `legal_actions` already leaves the charmer out of a Charmed actor's harmful targets (core `path_to_target` validates the action, which refuses `NotCharmer`), so the list needs no filter of its own. The English seat's condition lines stay the engine's text. Tests with no model: `seat_lines::tests::held_stuck_and_afraid_lines_read_as_vera_asked`, `choices::tests::escape_lines_mark_the_heros_strong_side`, `a_frightened_heros_refused_step_names_the_source`, `a_charmed_heros_refused_blow_names_the_charmer`. The frozen `contract/seat/goldens/words.json` still holds the panel's «в путах»; it changes with the app's own words (N22), not by hand.

Vera's read: quoted in the PR

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 26, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P2: not an exit row (design §11, §15 question 8); owed before the first pack places a grappler, a frightener or a charmer, where it becomes P1. Waits on: CON-55 (the cutover), CON-71. Size: Yan's, from the design's list; the design gives none.
