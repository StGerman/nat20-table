---
type: Task
id: MAP-50
title: "Quests and the world as the pack: worlds/wend/quests/<id>.md and world.json, scenes in worlds/wend/scenes/, and the Wend packs leave scenarios/"
pri: P2
dest: Ours
size: L
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §6.1, §6.4, §6.6, §6.7 items 2, 4 to 6 and §6.9 step 3 (decision 0116; Stas, 2026-12-05 10:30Z: the world is the pack, the quest is the unit of story). Today each adventure is a pack in `scenarios/` with its own `campaign.json`, prose, people's turns, deck and scene files, and nothing shows which quest follows which.

Done means:
- `worlds/wend/world.json` gains what is the world's, from today's packs: title, licence, credit, lore, `glossary_ru`, `anchors_ru`, `glyphs` (until the frozen page that uses them goes) and the named foe kinds (`stat_blocks`), beside MAP-47's default table; every field of today's three `campaign.json`/`adventure.json` files has a destination here, in a quest's header, or is named as dropped in the PR. `lore/the_wend_valley.md` becomes `worlds/wend/lore.md`.
- One quest per Wend pack, its id the pack's: `quests/fair_in_wend.md` (Odda and the grain) and `quests/the_way_back.md` (Fenn's salt), as §6.4. Header: `id`, `title`, `title_ru`, `giver`, `follows`, `start`, `scenes`, `people`, and the clock and contract in the engine's own types (`map`, `start`, `day`, `hour`, `route`, `caravan`, `escort`, `day_limit`, the scene each place loads). Text: the Brief by the bible's form with "Carries in" and "Leaves", written by Zoya; "How it runs", today's `prose/adventure.md`; "People in this quest", the turns MAP-48 left in `prose/npcs/`, word for word.
- The table writes each road quest's `campaign.json` from its header, as `pack:places` writes scene files; on the day it lands it equals today's, byte for byte (§6.7 item 5).
- The packs' `npcs[]` go: `id` into `people`, `creatures` into the scenes' `here` and `later` (decision 0115), the turn into the quest. Every other field of today's `campaign.json` has a home in §6.1 or §6.4, or the PR names one.
- Every scene of the world sits in `worlds/wend/scenes/`, flat, landing there as MAP-41 to MAP-44 convert it to text: the drawn scenes of `odda.json` and `fenn.json` straight there, not into a pack. `scenarios/fair_in_wend/` and `scenarios/the_way_back/` go.
- The Narrator reads the quest's text and, for each person in `people`, `people/<id>.md` then their turn (§6.6); the play command names a quest.
- Loading a quest refuses one whose `people` names an id with no record or whose `scenes` names a scene that does not exist (§6.7 item 2; a load refusal, since `pack:check` was dropped, F21); MAP-48's Rule 3 test covers `quests/` (item 4). Item 6, listing a deed a scene writes and no quest's scene reads, goes with `pack:check`: it refused nothing.

Check: the written `campaign.json` equals today's for both quests; loading refuses a planted quest for item 2, and the Rule 3 test fails on a planted line for item 4; the Narrator's text holds each sentence of today's adventure prose and turns once: test, no model. Zoya's two Briefs and her board check: a person. Lands before AGT-165's runs, which then read the quests, or after them; nothing on the exit's path waits on it.

The Silent Mill becomes the world's third quest when its scenes convert to text, last (text scenes design §8 item 4; roadmap "the Mill plus glue"), and `scenarios/` goes with it. No row holds that conversion yet; until one does, the Mill loads from `scenarios/the_silent_mill/` on today's reader.

Waits on: MAP-41 to MAP-44 (the scenes it places), and so MAP-45 and MAP-46's proof; MAP-47 and MAP-48 (characters and people out of the packs first, so each file moves once).

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §6.9 step 3, after Stas's three inputs (10:30Z) and his answers to q7 to q9 (10:40Z). Lands only after table #617 merges. Price 38 to 54 USD (the quest reader and `world.json`, a `campaign.json` writer checked byte for byte like MAP-42's generator, two quest files of moved prose plus Zoya's two Briefs, the quest's load refusals); Stas's review 0.75 to 1.0 h (the two Briefs). No run bought: AGT-165's pair reads the quests if this lands first.

2026-12-11, decision 0124 (Stas's card 14:51Z; folded into this milestone at his word 15:04Z, table #692): `pack:check` was dropped (F21): item 2 became a load refusal, item 4 stays a test, item 6 went; Yan reprices it a little smaller.
