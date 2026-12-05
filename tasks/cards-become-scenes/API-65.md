---
type: Task
id: API-65
title: "Contract and engine: place_creature.npc, start_fight with surprised, surrender, end_reasons and on_end"
pri: P1
dest: Ours
size: M
state: done
area: "1. API contract and server (E1 follow-ups)"
---

Text scenes design §4 and §8, PR 1 (decision 0115), under Rule 1; all additive (Rule 2). Today the Narrator's own fight has no surprise, no surrender condition, no early end and no `on_end`, so it ends only when a side is down and writes no deed; a person it places has no `npc` (protocol §4.4).

Done means:
- `place_creature` gains `npc?`, a person id, DM-only as a scene creature's (Rule 3); the engine refuses to place a person the world remembers dead, as `load_scene` leaves one out today.
- `start_fight` gains `surprised?`, `surrender?`, `end_reasons?` and `on_end?`, in the scene file's own types; the engine holds the fight to them as it holds an authored encounter.
- `on_end` is read only at a party win that leaves no hostile creature standing in the scene; the first rule that holds writes its deed and no other does; then the rules are spent.
- `on_end` with `end_reasons` is `bad_request`.
- A `surrender` rule with no `yielded` list holds for any surrender.
- Protocol §4.4 and §4.10 rewritten (the Narrator may name a side surprised; "no surprise, no surrender condition and no early end" goes); the visibility table places `npc` and the terms in DM view only.
- A fixture as design §6 row 4 lists it; one CHANGELOG line; `npm run gen` committed.

Check: design §6 row 4, the fixture's replay: a surrender taken writes `snitt_yielded`; a surrender refused and fought out, and a win with no surrender, each write `yard_to_the_end`, never both; a first fight with one wolf writes nothing and the yard's surrender after it still writes `snitt_yielded`; `on_end` with a flight is refused: test, no model.

Waits on: nothing.

## Status

Done in the PR that carries this row (stacked on table #601): contract `1.0.0-dev.82`, fixture `fight_terms.jsonl` on the bare test scene `terms_yard`, protocol §4.4, §4.10 and the visibility table, the shared check `encounter_terms_problem` in the server's `scene.rs`. Found on the way and settled in protocol §4.4: a `surrender` rule may stand in a fight with no surrender condition, where it never holds, since the client sends the header's rules with every fight; and the terms are checked before any creature turns hostile. The Narrator's tools and the header that carries `on_end` are MAP-45. Copilot's round on table #603: a fight that ends in its opening turns reads `on_end` as an own fight does; a placed person carried into the next scene with the party is still that person there (test `a_placed_person_carried_into_the_next_scene_still_dies_as_themselves`); a creature placed as nobody under a handle a person fled from is not that person. Left open as API-66: a roster person placed by the Narrator.

Written 2026-12-04 from `docs/design/text-scenes-design.md` §8 (table #599, decision 0115), after Stas answered its §9 questions (2026-12-04 22:46Z, «Все да»). Price 28 to 34 USD (API-64's contract-only 15 to 16, plus engine behaviour of about a third of ENG-52); Stas's review 0.5 to 0.75 h (contract and protocol). Lands only after table #599 merges.
