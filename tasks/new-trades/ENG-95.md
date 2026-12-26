---
type: Task
id: ENG-95
title: "An Incapacitated creature may still walk"
pri: P2
dest: Fork
size: S
state: todo
---

By SRD 5.2.1 Incapacitated takes a creature's action, Bonus Action, Reaction, Concentration and speech, not its Speed. So a Stunned creature, or one Turn Undead caught, may walk on its turn; Paralyzed, Petrified and Unconscious set Speed 0. Core's `should_skip_turn` (`systems/combat.rs`) skips the whole turn of any Incapacitated creature. Core #266 made one exception, for a turned Undead that can flee.

Done: the turn is skipped only when the creature can neither act nor walk; a player may walk a Stunned hero, and a scripted foe has a rule for what it does then (design rule T4 now says it ends its turn).

Lowest layer (decision 0080): a test with no model (core).

## Status

todo. Filed 2026-12-26 from API-85.
