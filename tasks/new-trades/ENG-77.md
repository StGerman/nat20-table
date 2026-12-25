---
type: Task
id: ENG-77
title: "The Light property's extra attack, and the Two-Weapon Fighting style"
pri: P1
dest: Fork
size: S
state: done
---

Core has no Bonus Action attack with a second Light weapon, so Nick and the Two-Weapon Fighting style have nothing to ride on.

Done: rule Li1 (design §5): after the Attack action with a Light weapon, one attack as a Bonus Action with a different Light weapon, no ability modifier to its damage unless negative; the SRD's Two-Weapon Fighting feat adds it; the Fighter's, Paladin's and Ranger's Fighting Style lists offer it.

Lowest layer (decision 0080): a test with no model (core); exit row 3.

## Status

done 2026-12-24 in core #186: `systems/light.rs`, `action.light_extra_attack` with one charge per hand, and the Two-Weapon Fighting feat on the Fighter's and Paladin's Fighting Style lists (the Ranger's list comes with the Ranger, ENG-80). A monster gets no extra attack: it does only what its stat block says (the Goblin Minion's two daggers), the thread's call, told to Stas. Things' ENG-88 Light half is closed by this PR.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 3, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-6.
