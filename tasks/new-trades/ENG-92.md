---
type: Task
id: ENG-92
title: "Swap a feat's cantrip when a class level is gained (Druidic Warrior, Blessed Warrior, Magic Initiate)"
pri: P1
dest: Fork
size: S
state: partial
---

Druidic Warrior (Ranger) and Blessed Warrior (Paladin) say "Whenever you gain a Ranger (Paladin) level, you can replace one of these cantrips with another Druid (Cleric) cantrip". Magic Initiate's Spell Change says the same for its spells at any new level. Core's level up has no prompt for it: `ReplaceSpells` covers only a class's own spells.

Done: at a level up, an optional prompt to replace one spell a feat granted with another from that feat's list, for these three feats.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

partial 2026-12-26: core #272 asks the swap for the three feats at the levels each names, and the table knows how to ask it, by the feat's name. It is asked once the table pins that core, in the next PR. Found on the way: ENG-97, ENG-98.

Filed 2026-12-25 from ENG-84 (core #233). It is dropped with box `new-trades` in `ranger.test.json` and `paladin.test.json` ("Fighting Style / … cantrip swap at a … level"), and noted in the Magic Initiate feats' `_comment`. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z).
