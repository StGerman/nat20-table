---
type: Task
id: ENG-84
title: "The class kit: what the two pilot classes could not say in JSON and Lua"
pri: P1
dest: Fork
size: M
state: todo
---

Risk 2 (design §13): how much of a class is registry JSON is not known until the pilots (CHR-20, CHR-21) are built.

Done: each part the Ranger and Sorcerer pilots needed in Rust, one PR per part if it needs Rust; the later classes use them.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

todo. From the Ranger pilot (core #228), four parts JSON and Lua can't say:
1. A level-up prompt for Expertise in a skill the hero is proficient in. Deft Explorer needs it, and so do the Rogue and the Bard.
2. A feat whose granted spells are cast with a named ability. Granted spells use the highest of Intelligence, Wisdom and Charisma today. Druidic Warrior needs it, and so does the Paladin's Blessed Warrior.
3. An extra attack with the same weapon against another creature, for Horde Breaker. Lua can't tell an attack's hand, and the charge must lapse the way Light's does.
4. A choice asked again at a Short or Long Rest, for changing the Hunter's Prey.

From the Sorcerer pilot (core #229), which needed no Rust, two more parts:
5. A spell save DC bonus from an effect, for Innate Sorcery's +1.
6. A spell slot above the maximum that vanishes at a Long Rest, for Font of Magic's created slot. A Lua `add_resource` raises the maximum for good.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 10, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CHR-20, CHR-21.
