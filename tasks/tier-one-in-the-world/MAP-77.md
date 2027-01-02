---
type: Task
id: MAP-77
title: "The Summons wave: what is called, and who calls it"
pri: P1
dest: Ours
size: M
state: todo
---

No one in Wend calls a creature.

Done: the ratcatcher's Pipes of the Sewers, Tobin's Bag of Tricks, the troll's hand in a jar, a caster for the summoning spells, and the items left; the surveyor's Floating Disk and Homunculus stand in «Дамба» (MAP-82). Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; then one small all-AI scene that meets the mechanic, a live run smaller than an exit run (row 5).

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 9 (table #906). Waits on: DAT-14, Summons (`tasks/summons/`): API-139 for a caster and the Floating Disk, API-140 for the pipes, the bag, the troll's hand and the other items, API-141 for Find Steed; the Homunculus also flies (Wings).

2027-01-02, from the Summons design (accepted that day; §4.3, §8, §18): this row places a scroll of Find Steed or a horse for sale, since nobody at tier 1 has the slot. It also answers what a familiar is in Wend (Zoya: a beast somebody keeps) and whether Mother Sedge calls one.
