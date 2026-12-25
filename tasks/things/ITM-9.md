---
type: Task
id: ITM-9
title: "Magic items' base: the magic-item seed, +1 weapon, shield and ammunition, Adamantine and Mithral Armor"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Core has a weapon's `Enchantment(+N)` and nothing for a shield or ammunition; no magic-item seed.

Done (design PR 5, rules M1 and M2): the magic-item seed under `core/tests/data/` checked against the SRD 5.2.1 wiki; a magic weapon or armour names its base item and inherits its properties and mastery; the +1 weapon, shield and ammunition (uncommon; armour +1 and every +2 and +3 are Rare and out); Adamantine and Mithral Armor. Lowest layer: a test with no model (core).

## Status

done 2026-12-24, core #193. The magic-item seed `core/tests/data/srd-5.2.1-magic-items.json` holds 90 Common and Uncommon rows (a Rarity Varies item by its kinds), 26 of them held for other boxes. 60 family members in `items/magic/`, written by `gen_magic_families.py`, each name their base under `item.base`. Adamantine Armor is the `no_critical` modifier. The +1 ammunition is data only, because arrows are not counted. Spell Scroll levels 2 and 3 moved to ENG-91. Pinned by the Things pin bump after ENG-91's first part.
