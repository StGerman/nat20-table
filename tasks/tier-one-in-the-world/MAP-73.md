---
type: Task
id: MAP-73
title: "The Things wave: magic items on people, in finds and in stocks"
pri: P1
dest: Ours
size: L
state: partial
---

No tier 1 magic item is in Wend.

Done: the 58 items Things landed, on people (two at most), as finds and in stocks (eight at most, a line each on where it came from), by Zoya's homes: Brannock's wand, Rufus's Sending Stones, Fenn's Dust of Dryness, the Larder's chest; +1 arms from a far trader, never from war graves. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; then one small all-AI scene that meets the mechanic, a live run smaller than an exit run (row 5).

## Status

partial, 2026-12-26: studio #50 puts all 57 items this row waited for on people of Wend, in Selma's stock and in the ward's chest (Full Board, scene 2, the header's `finds`); their `waits_on` cells are cleared. The 58th that Things landed, the Immovable Rod, is MAP-82's. The other 21 come with MAP-75 to MAP-78.

Row 5, first try, 2026-12-27: the ward alone, all AI, run `full_board-2026-12-27T08-28-57-115Z` (on Stas's Mac, not in nat20-runs; the table at dfca1b5e, a copy of the pack cut to scene 2, its opening naming the chest with the key in it). It ended on `held_the_bed` in 5.5 minutes with the audit and the leak scan clean, but nobody opened the chest: the opening ends on a question, and every player answered that. So no find has been laid in a live game yet. A next try must make the thing that holds the find what the scene asks about.

Left: a live scene in which somebody opens what holds a find and the Narrator lays it (exit row 5): a second small scene, or the first live run of this pack where it happens. Owed: a theft from the ward's chest raises somebody's debt, and nothing reads it yet (Full Board, scene 4, "the ten names").
