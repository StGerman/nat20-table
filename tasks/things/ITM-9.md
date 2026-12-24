---
type: Task
id: ITM-9
title: "Magic items' base: the magic-item seed, +1 weapon, shield and ammunition, Adamantine and Mithral Armor"
pri: P1
dest: Fork
size: M
state: todo
area: "2. Items"
---

Core has a weapon's `Enchantment(+N)` and nothing for a shield or ammunition; no magic-item seed.

Done (design PR 5, rules M1 and M2): the magic-item seed under `core/tests/data/` checked against the SRD 5.2.1 wiki; a magic weapon or armour names its base item and inherits its properties and mastery; the +1 weapon, shield and ammunition (uncommon; armour +1 and every +2 and +3 are Rare and out); Adamantine and Mithral Armor. Lowest layer: a test with no model (core).

## Status

todo, after ENG-88. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
