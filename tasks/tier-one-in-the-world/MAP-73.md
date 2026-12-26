---
type: Task
id: MAP-73
title: "The Things wave: magic items on people, in finds and in stocks"
pri: P1
dest: Ours
size: L
state: todo
---

No tier 1 magic item is in Wend.

Done: the 58 items Things landed, on people (two at most), as finds and in stocks (eight at most, a line each on where it came from), by Zoya's homes: Brannock's wand, Rufus's Sending Stones, Fenn's Dust of Dryness, the Larder's chest; +1 arms from a far trader, never from war graves. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; then one small all-AI scene that meets the mechanic, a live run smaller than an exit run (row 5).

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 9 (table #906). Waits on nothing since 2026-12-26: DAT-14 is done and Things closed with 58 of the 79 at the table's pin (table #1081). The other 21 come with Summons, Wings, Water and the long tail (MAP-75 to MAP-78). A record's `carries.items` exists today, so persons can start. A find is a text scene's `finds` in its header since 2026-12-26 (`milestone.md`, Status).
