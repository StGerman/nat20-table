---
type: Task
id: ITM-16
title: "A5E-only gear lands: batch A, 67 items"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Done: the gear DAT-12 sorts into batch A (`srd-coverage/a5e-vs-srd521/a5e-only-items-sorted-2026-12-25.csv` in the shared files): plain items, the six herbs (+1d4 on one ability's saves for an hour), Curare and the advanced and potent poisons (as Basic Poison), the flash bomb, tanglefoot bag and unstable arcanum, the standard lantern, the five foci and seven instruments, each rewritten to 2024 terms with the A5E notice line (decision 0152) and an account. Lowest layer: a test with no model (core).

## Status

done 2026-12-25: core #218 (62 items: the herbs, the lantern, the instruments, the foci, the flash bomb and tanglefoot bag, the plain gear) and core #221 (Curare and the advanced and potent poisons, on a new attack rider that rides a coat on any weapon that cuts or pierces, deals damage only on a failed save and is spent with the hit; the Stunned condition), pinned here at fork master edc0fd8. The fork's `NOTICE.md` carries the A5E line; `core/tests/a5e_equipment_seed.rs` checks every item against the A5ESRD's costs and weights and its account. Spellbook is SRD 5.2.1's too, so it stays core's. The unstable arcanum moves to ITM-15 (a blast at the start of the next turn). Rewrites: an expertise die is 1d4; a poison is applied as a Bonus Action, as Basic Poison; the flasks' improvised attack is a save alone; the tanglefoot bag's Grappled is Restrained; Supply is rations.
