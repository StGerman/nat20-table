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

Done: the 56 items Things lands, on people (two at most), as finds and in stocks (eight at most, a line each on where it came from), by Zoya's homes: Brannock's wand, Rufus's Sending Stones, Fenn's Dust of Dryness, the Larder's chest; +1 arms from a far trader, never from war graves. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; then one small all-AI scene that meets the mechanic, a live run smaller than an exit run (row 5).

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 9 (table #906). Waits on: DAT-14. All 56 are at the table's pin (the last 5 with ITM-14, 2026-12-26). A record's `carries.items` exists today, so persons can start; a find has no data form (`milestone.md`, Status).
