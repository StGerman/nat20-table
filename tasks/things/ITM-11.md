---
type: Task
id: ITM-11
title: "Magic items that work while worn or carried"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Done (design PR 10): the data items of the recount (`srd-coverage/things-magic-items-recount-2026-12-24.csv`) that work while worn or carried, Weapon of Warning and Wand of the War Mage among them, each with its account in `core/tests/data/items/<id>.test.json`. Lowest layer: a test with no model (core).

## Status

done 2026-12-25: core #199, #200, #202 to #208, pinned by this PR. Every ITM-11 row of the magic-item seed is in core with its account file. New rules on the way: an ability score floor (Gauntlets of Ogre Power, Headband of Intellect), immunity to one spell (Brooch of Shielding), proficiency with named weapons and damage on them (Bracers of Archery), a lowest d20 face on a save and doubled Hit Point Dice healing (Periapt of Wound Closure), actions of worn items (Periapt of Health), damage reduced by dice (Ring of Warmth), an initiative aura (Weapon of Warning) and a reaction that takes damage off a roll (Gloves of Missile Snaring). What each leaves out is under `dropped` in its account file.
