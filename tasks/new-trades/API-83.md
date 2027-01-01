---
type: Task
id: API-83
title: "Pin after the rules, the monster policy rule T1, and the bench of the Mill's fights before and after mastery"
pri: P1
dest: Ours
size: M
state: done
---

The table's core pin must reach the rules (ENG-50 core half to ENG-83) before any trade opens.

Done: the pin moved in its own `table:` PR (Rule 5); T1; a seeded bench of the Mill's two fights before and after Weapon Mastery reaches Bren, Torva and Kit, in the PR body for Stas to read (scope exit row 6).

Lowest layer (decision 0080): a test with no model (table), then a person (Stas reads the bench); exit rows 6 and 7.

## Status

done 2027-01-01: Stas read the bench and lets the numbers stand («Да пойдет», project thread, 2027-01-01 12:57Z; exit row 6). The pin moved in table #922 and the pins after it. T1 is the bestiary's test in `adapter/conditions.rs`, which reads every condition of the pinned core. The bench of the Mill's two fights is in this task's PR, 240 fights with no model: the party comes out of the yard with 5 more Hit Points of 75 and falls less often, and the fights stay as long. Push and Cleave have names a player can read, a Push is offered only in a fight, and an attack with any SRD weapon reads in Russian (six did).

Earlier note:

todo. Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 27, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: ENG-50 (core half), ENG-51, ENG-77 to ENG-83; one pin PR open at a time with Things (scope §7).

Carried here from ENG-78 (2026-12-24): core #189 gives a Push weapon's attack a second form, `action.melee_push_attack` and `action.ranged_push_attack`, and the engine makes `action.cleave` by itself after a hit. With the pin, the table names both forms of the attack in the attack list (design §10: "knock him back", and a second label that Vera can believe in place of "keep him where he is"), and tells Cleave's attack as one more roll.
