---
type: Task
id: ENG-95
title: "An Incapacitated creature may still walk"
pri: P2
dest: Fork
size: S
state: done
---

By SRD 5.2.1 Incapacitated takes a creature's action, Bonus Action, Reaction, Concentration and speech, not its Speed. So a Stunned creature, or one Turn Undead caught, may walk on its turn; Paralyzed, Petrified and Unconscious set Speed 0. Core's `should_skip_turn` (`systems/combat.rs`) skips the whole turn of any Incapacitated creature. Core #266 made one exception, for a turned Undead that can flee.

Done: the turn is skipped only when the creature can neither act nor walk; a player may walk a Stunned hero, and a scripted foe has a rule for what it does then (design rule T4 now says it ends its turn).

Lowest layer (decision 0080): a test with no model (core).

## Status

done 2026-12-26. Core #283 gives a turn to a creature that can't act and has a Speed; core #285 refuses it what costs no action, Action Surge first of all, which the table's own test found. A scripted foe in that state stays where it is and ends its turn (`adapter/game/policy.rs`).

Earlier note:

todo. Filed 2026-12-26 from API-85.
