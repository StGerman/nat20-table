---
type: Task
id: MAP-45
title: "Text scenes: the scenes/<id>.md reader, the bare scene from the place record, the guard, and the Narrator's tools to stand a scene"
pri: P1
dest: Ours
size: L
state: todo
area: "7. Maps and scenario (E7)"
---

Text scenes design §3, §5 item 2 and §8, PR 2 (decision 0115). Today a scene is hand-written JSON (14 files, 1,621 lines) and the Mill's Narrator has neither `place_creature` nor `start_fight`.

Done means:
- The game reads `scenes/<id>.md`: a header (`place`, `title`, `here`, `later`, `on_end`, `checks`, and for a drawn scene `draw` and `decision` in today's types), then the prose with "Who is here". The skeleton's scene entry shrinks to the id in the pack's order.
- `pack:places` generates the bare scene of each place (anchors and the way in); the table loads it. No scene file is written by hand.
- The guard of design §3.3 step 4: the table refuses the opening narration while a person of `here` does not stand in the scene and is not dead.
- The Narrator's tools: `place_creature` with a person (`npc`), `start_fight` with its terms (`surprised`, `surrender`, `end_reasons`; `on_end` added by the table from the header, never by the Narrator), and `becomes{handle, person}` for a `later` person; decision 0114's `dress` follows the placement unchanged.
- The Narrator's prompt lines: stand who the text says before the opening, in one response; name a side surprised only on a check the engine rolled (§3.4).
- `pack:check` of design §5 item 2: the header's schema; every backticked id a real creature-list entry, anchor of its place, person, scene, flag or deed; every header deed read somewhere.

Check: design §6 row 1, `pack:check` accepts the text yard and fails on a planted scene for each check of §5 item 2: test, no model.

Waits on: API-65.

## Status

todo. Written 2026-12-04 from `docs/design/text-scenes-design.md` §8 (table #599, decision 0115), after Stas answered its §9 questions (2026-12-04 22:46Z). Price 38 to 48 USD (reader, generator, guard, three tools and prompt lines: above MAP-42's 30 to 32); Stas's review 0.75 to 1.0 h (prompt lines included). Lands only after table #599 merges.
