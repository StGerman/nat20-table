---
type: Task
id: MAP-78
title: "The long tail wave: oozes, illusion, size, climbing and jumping"
pri: P1
dest: Ours
size: M
state: todo
---

The small rules have no scene that shows them.

Done: the Gray Ooze in a Highsteads peat cutting, the Rust Monster on the iron cargo (it reads `tracked_the_iron` and `scared_off_the_iron_thieves`), the shrunk salt sack at the gate, the prologue's illusion met again in Saltmouth, the Gelatinous Cube and the climb at the Larder. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; then one small all-AI scene that meets the mechanic, a live run smaller than an exit run (row 5).

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 9 (table #906). Waits on: DAT-14, API-98, the long tail (`tasks/long-tail/`: ENG-113, ENG-114, ENG-115, ENG-117, ENG-119, ITM-21), and Walls and cover (no rows yet) for climbing and jumping; MAP-72 for the Larder.

2027-01-02: climb and jump moved to Walls and cover (`tasks/walls-and-cover/`; Stas), so the climb at the Larder and the climbing and jumping entries also wait on that box.
