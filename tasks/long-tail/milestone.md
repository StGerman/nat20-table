---
type: Milestone
title: "Long tail («Длинный хвост»)"
description: "The small SRD tier 1 rules no other box carries: worn gear, split, engulf, ethereal, size change, made things, two illusions (KR B9); a v1.0 gate since 2026-12-24; no number until Stas gives one"
state: open
---

# Goal

Each small rule that no other box carries works in the engine. Count of 2026-12-11 (<https://claude.ai/artifact/2wPSW5KQkWmdSDGCZH9jc5>):

- **Rules left** (checked in the fork 2027-01-02): worn gear, split, engulf, the Ethereal Plane, one size up or down, made things, a rolled table, two illusions, and seven clauses core left out. Metamagic, possession and most of swallowing are built already.
- **12 items land last with this box:** 6 monsters, 3 spells, 3 magic items. Ghost, Specter and Will-o'-Wisp, with incorporeal movement, went to Wings.
- **Climb and jump** went to Walls and cover (`tasks/walls-and-cover/`), with the 8 items that need only them (Stas, 2027-01-02).
- **Things that wait for this box** (`held` in core's item seeds; the A5E ones are ITM-15): the Deck of Illusions, the Potion of Growth, the Robe of Useful Items; seventeen A5E items, one small rule each or shared by two or three.
- **From New trades** (`dropped` in core's `core/tests/data/classes/`): Enlarge/Reduce, Goodberry, Phantasmal Force; a Druid's change of a known form on a Long Rest, and gear dropped or worn in a form; a Monk's Dexterity for Grapple and Shove, and a deflected attack sent at someone other than the attacker; a Thief's spell from a magic item with Fast Hands.
- **Waits on** the first core PR of Summons, for Split only.

Scope `docs/scope/long-tail-scope.md`, design `docs/design/long-tail-design.md`, decision 0185: accepted 2027-01-02 on Stas's answers (A5E leftovers after v1.0; plain gear can be destroyed for good; a smith mends it, in v1). The smith has his own design, in the next PR.

# Exit criterion

The scope, §6, and the design, §11, each row naming its lowest layer (decision 0080).

# Tasks

They come next, from the design's §10.

# Status

open, no number. Folder made 2026-12-24: the whole SRD tier 1 gates v1.0, the items that need new engine rules included (Stas, 2026-12-24 07:22Z, on a card about the v1.0 scope: «Весь первый ярус SRD», against Claude's recommendation). Before that the box was a backlog row in `docs/roadmap.md`, section "SRD tier 1", with no files (2026-12-11). Place in the order: `docs/roadmap.md`, section "SRD tier 1".
