---
type: Task
id: ENG-91
title: "Casting a spell from an item, and Spell Scrolls"
pri: P1
dest: Fork
size: M
state: todo
area: "2. Items"
---

No item can cast a spell in core today (scope §3 item 4).

Done (design PR 8, rules Cs1 and Sc1): an item's action casts a registry spell with the item's numbers or the wielder's, as the item says; a Spell Scroll casts its spell for a creature that has it on its class list and is otherwise refused. First items: Wand of Magic Missiles, Circlet of Blasting, the Spell Scroll family for the cantrips and level 1 spells on `master`. Lowest layer: a test with no model (core).

## Status

todo, after ENG-90. Open question from the design: can an item's action carry its own DC and attack bonus as data; if not, this row is engine code. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
