---
type: Task
id: ENG-78
title: "Weapon Mastery: the eight properties, the field on every base weapon, and the feature of the Barbarian, Fighter and Paladin"
pri: P1
dest: Fork
size: M
state: done
---

Weapon Mastery is a level 1 feature of five classes and core has none of it (PROGRESS.md: "Weapon Mastery Properties are not implemented").

Done: rules M1 to M12 (design §5): the `mastery` field on each base weapon core has; mastery kinds follow the weapons a hero carries, and only Push is asked, before the swing (M2, M3); Cleave, Graze, Nick, Push, Sap, Slow, Topple and Vex by SRD 5.2.1; the feature for the Barbarian, Fighter and Paladin, so Bren, Torva and Kit have it (scope §9 question 5, yes).

Lowest layer (decision 0080): a test with no model (core); exit row 3.

## Status

done 2026-12-24 in core #188 (the property on every base weapon, the feature, Graze, Sap, Slow, Topple, Vex) and core #189 (Cleave, Nick, Push, kinds fixed at a Long Rest), by rules M1 to M12. Push's second form is `action.melee_push_attack` or `action.ranged_push_attack`; the table's attack list and its two labels go with the pin, API-83. Cleave is made by the engine after the hit's action; the table shows it as one more attack roll.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 4, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: ENG-77.
