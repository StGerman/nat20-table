---
type: Task
id: ENG-76
title: "Paladin, levels 3 and 4: Channel Divinity, the Oath of Devotion, Blessed Warrior and Divine Sense"
pri: P1
dest: Fork
size: M
state: done
---

Kit's oath is the SRD's Oath of Devotion as written (decision 0151). From SRD 5.2.1: Channel Divinity with Divine Sense (two uses, one back on a Short Rest); Sacred Weapon as part of the Attack action (10 minutes, Charisma to the weapon's attack rolls, Radiant or normal damage, light); the oath spells Protection from Evil and Good and Shield of Faith. It also needs Purify Food and Drink, and Command's Drop and Halt enforced: core tells them today and enforces nothing.

Check: Sacred Weapon spends one Channel Divinity and adds Charisma to the longsword's attack rolls for 10 minutes; the oath's spells are always prepared; a creature that fails Command's save drops what it holds, or doesn't move, act or react: tests in `core/tests/`, no model.

Since New trades' design (table #905, §12 PR 14) this row also carries level 4 (the Ability Score Improvement on ENG-50), the Blessed Warrior option of the level 2 Fighting Style, and Divine Sense on the knower's own sheet (decision 0153, 4A), with its consecrated-places clause dropped until a pack hallows a place (Zoya, design §16).

## Status

done 2026-12-30: core #292 has Channel Divinity, Divine Sense, the Oath of Devotion with Sacred Weapon and its spells, and level 4, tested in `core/tests/class_paladin.rs`; it is at the table's pin (API-86). Purify Food and Drink, Blessed Warrior and Command's Drop and Halt were built before it. Not built: imbuing the off-hand weapon while the main hand holds a Melee weapon too, and ending Sacred Weapon early at will. What Divine Sense finds is on the knower's own sheet (`revealed`, contract `1.0.0-dev.116`, fixture `divine_sense.jsonl`) and is said once at their seat.

Before: the core PR goes ahead with New trades; only Kit's own level 3 build waits until the Mill is played with Kit at level 2 (design §15 question 9, as recommended; earlier: "After the Mill is played with Kit at level 2", Stas, table #885). Waits on: DAT-6, ENG-78.
