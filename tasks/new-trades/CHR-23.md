---
type: Task
id: CHR-23
title: "The old four's gaps: the Cleric's Thaumaturge and Turn Undead, the Wizard's Ritual Adept, Arcane Recovery and Scholar"
pri: P1
dest: Fork
size: S
state: done
---

The Cleric offers only Protector and Divine Spark; the Wizard lacks three features of levels 1 and 2.

Done: the five features by SRD 5.2.1 (K1 to K3); Turn Undead on Frightened and Incapacitated, which core has.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-25. Core #243 (fork master 1c8638b), pinned by the table PR that moves `content.lock` to studio #24 (Ilsa's Scholar answer, the Wizard template's `level_two_skills`).

- Thaumaturge: a Cleric cantrip, and Wisdom on Intelligence checks with Arcana or Religion.
- Turn Undead: Frightened and Incapacitated on a failed Wisdom save, ended by damage or the Cleric's death. Every hostile Undead within 30 feet is a target, a choice made for the player. Not built: the end when the Cleric is Incapacitated, dropped to `none` in the class account.
- Arcane Recovery: made at the first Short Rest that finds a slot spent, highest slots first, a choice made for the player.
- Scholar: Expertise among its six skills, through the prompt's new `among`.
- Ritual Adept: `rituals_unprepared`. Core's spellbook holds only as many spells as she prepares, where the SRD's holds six at level 1 and two more a level, so in play her book seldom holds a Ritual she has not prepared until the book grows. The account drops that clause to the long tail, which takes its tasks after its scope (regulate first).

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 16 (table #905).
