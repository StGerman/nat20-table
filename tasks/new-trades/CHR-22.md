---
type: Task
id: CHR-22
title: "Warlock, levels 1 to 4: Eldritch Invocations, Magical Cunning and the Fiend Patron"
pri: P1
dest: Fork
size: M
state: done
---

Upstream's Warlock has Pact Magic only; the Fiend Patron is an empty file.

Done: Invocations (those that need no rule outside this box; Pact of the Chain waits on Summons), Magical Cunning, the Fiend Patron by SRD 5.2.1 (K1 to K3).

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-25: core #239 (Magical Cunning, Dark One's Blessing, the Fiend's spells), core #240 (the Invocations choice and seven of them: Agonizing Blast, Eldritch Spear, Repelling Blast, Devil's Sight, Eldritch Mind, Fiendish Vigor, Lessons of the First Ones), core #241 (Pact of the Blade, Pact of the Tome); pinned by this task's table PR. Choices made for the player: Repelling Blast always pushes the full 10 feet; the Blade uses Charisma when it is the higher and turns its damage to the type the target minds most; the Tome's spells are chosen once, not again at each rest. Handed on: Armor of Shadows to DAT-8 (Mage Armor), Mask of Many Faces and Misty Visions to DAT-10 (Disguise Self, Silent Image); Suggestion, the Fiend's level 3 spell, waits on its spell batch; Pact of the Chain on Summons; Otherworldly Leap on climb and jump. Not built: the Blade's bond ending when the weapon lies 5 feet away for a minute, and the weapon or book as a Spellcasting Focus.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 15, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-6, ENG-84.
