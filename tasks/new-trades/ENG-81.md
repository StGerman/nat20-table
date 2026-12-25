---
type: Task
id: ENG-81
title: "After the roll: a held die given by another, a die taken from another's roll, damage taken off a hit"
pri: P1
dest: Fork
size: M
state: done
---

Bardic Inspiration, Cutting Words, Deflect Attacks and Slow Fall answer a roll after it is made. Core's reaction offer answers a roll before it is logged (Tactical Mind, Shield), but has no held die and no damage cut.

Done: rules A1 to A5 (design §5) as a kit; out of a fight a held die is rolled on the first failure (A4, decision 0153); Tactical Mind's Reaction removed (the SRD names none).

Lowest layer (decision 0080): a test with no model (core); exit row 3.

## Status

done 2026-12-25 in core #217 (merge d2b94ad), not yet pinned. A held die is an effect (`held_die`; Bardic Inspiration's d6): in a fight its holder is offered `action.held_die` on its own failed D20 Test and spends no Reaction; out of a fight the engine rolls it into the first failed test before the test is logged (A4). The bard's Bonus Action gives it to a creature within 60 feet that holds none, for an hour; her uses are her Charisma modifier, at least one, counted again on a Long Rest. Cutting Words takes a d6 off a successful check or attack roll, or a damage roll, of a creature not friendly to the bard within 60 feet that she can see; Deflect Attacks takes 1d10 + Dexterity + Monk level off a bludgeoning, piercing or slashing hit. Each die added or taken is its own entry on the roll (A1). Tactical Mind no longer spends a Reaction. Left for later rows: A5's trigger wording (the table, at the pin), A6's redirect (the Monk), Slow Fall (core has no falling), "who can see or hear you" (no hearing in core); the Bard and the Monk classes themselves.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 7, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-6.
