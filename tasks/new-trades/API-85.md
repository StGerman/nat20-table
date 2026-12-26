---
type: Task
id: API-85
title: "The monster policy and the new conditions (T4)"
pri: P1
dest: Ours
size: S
state: done
---

Scripted foes must act sanely against a sleeping, deafened or invisible hero.

Done: T4 (design §5), with seeded fights; the existing fights play as before.

Lowest layer (decision 0080): a test with no model (table); exit row 7.

## Status

done 2026-12-26. `adapter/game/policy.rs` holds the rule and its seeded fights. A turned Undead needed core first: core skipped its turn, so it stood where it was turned (core #266, pin table #1001). A charmed foe used to do nothing, or roar at its charmer, though another hero stood in reach. A hero asleep or deafened is a target as any other, and one Invisible to the foe comes after one it sees. No fixture moved, so the existing fights play as before. It did not wait for API-83, whose bench is still owed.

Left: core skips the whole turn of any Incapacitated creature, though by the SRD a Stunned one may still walk (ENG-95).

Earlier note:

todo. Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 30, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: API-83.
