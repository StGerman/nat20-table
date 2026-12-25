---
type: Task
id: ENG-79
title: "Unconscious and Deafened as conditions, with Sleep and Blindness/Deafness"
pri: P1
dest: Fork
size: S
state: done
---

Stas moved Unconscious and Deafened from the SRD bestiary to New trades (2026-12-12); core has neither as a condition a spell can lay.

Done: rules U1, U2 and D1 (design §5); Sleep and Blindness/Deafness cast, with their SRD numbers.

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-25 in core #215 (merge 6d7f2e2), not yet pinned: Unconscious is an effect with Incapacitated and Prone beside it, laid on every creature at 0 Hit Points and kept in step with its life state; a hit from within 5 feet is a Critical Hit through the new `critical_on_hit` modifier, which also stops Paralyzed from making every such attack hit. Deafened exists as an effect with no reader. Sleep (Wizard list) and Blindness/Deafness (Cleric and Wizard lists) are cast with their SRD numbers; damage or `action.shake_awake` wakes a sleeper; an Elf and a creature immune to Exhaustion pass without a roll; a second failure keeps the spell's time and Concentration. Lesser Restoration ends Blinded and Deafened. At the pin, a downed hero is Prone and hit with Advantage, and a crit from beside it shows as a hit whose damage is a Critical Hit's.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 5, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z).
