---
type: Task
id: MAP-44
title: "Three road places: the roadside camp, the hill track and the Millbeck toll bridge, and the road scenes stand at them"
pri: P1
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Design §16 question 7, PR 2c; Stas, 2026-11-28: «Делаем сразу после "Make scene pictures from NPC portraits"». Today all 31 road, night and bridge scenes stand at `river_road`.

Done means:
- Three place records in MAP-39's format (`worlds/wend/places/<id>.json`): Zoya's looks in both languages, anchors, props with `solid`, `cover`, `height_ft`, a day and a night picture each (six pictures), drawn in the scene-pictures style.
- A base scene at each place in *Fair in Wend* and *The Way Back*. From decision 0115: none is written; the place record is enough, and `pack:places` generates the bare scene.
- The roadside camp holds the 8 lowland night scenes and `roadfolk_fire` (9); the hill track the 10 slope scenes and the 2 barrow scenes (12); the toll bridge `millbeck_bridge` and `bridge_again` (2), with Col and Dunn standing there; `river_road` keeps the 9 lowland day scenes.
- Every drawn scene at a new place loads on its base, and every `fight.from` still names an anchor (decision 0124: no generated scene file).

Check: exit row 12: test, no model. Zoya reads each picture against its place: a person.

Waits on: MAP-42 (and so MAP-46's proof, decision 0115) and MAP-39 (place records, partial); starts right after the scene-pictures-from-portraits work, which has no row on main.

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 15 to 25 USD, the six pictures outside it; Stas's review about 0.5 h with the picture picks. No extra run: rows 9 to 11 cross all three places.

2026-12-04, decision 0115 (`docs/design/text-scenes-design.md`, table #599): no base scene is written. Repriced 13 to 23 USD (was 15 to 25); Stas's review about 0.5 h, unchanged.

2026-12-05, Won't Do (Stas, «ок по всем», on Lev's triage of the open phone UI items): takes the two road paintings that decision 0117 moves off the cards: the Millbeck bridge (Stas's pick, scenes-v1) becomes a picture of the toll bridge place, the roadfolk fire one of the roadside camp.

2026-12-11, decision 0124 (Stas's card 14:51Z; folded into this milestone at his word 15:04Z, table #692): no engine scene file is generated; a drawn scene loads on its place's bare scene.
