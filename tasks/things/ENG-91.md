---
type: Task
id: ENG-91
title: "Casting a spell from an item, and Spell Scrolls"
pri: P1
dest: Fork
size: M
state: partial
area: "2. Items"
---

No item can cast a spell in core today (scope §3 item 4).

Done (design PR 8, rules Cs1 and Sc1): an item's action casts a registry spell with the item's numbers or the wielder's, as the item says; a Spell Scroll casts its spell for a creature that has it on its class list and is otherwise refused. First items: Wand of Magic Missiles, Circlet of Blasting, the Spell Scroll family for the cantrips and level 1 spells on `master`. Lowest layer: a test with no model (core).

## Status

partial 2026-12-24. Part 1 is core #196, pinned by the Things pin bump. An item's `spells` entries cast a registry spell at a stated level, for the item's charges, with the save DC and attack bonus the item states, or else the user's: the best casting class's ability or +0, plus the Proficiency Bonus. The casts are offered for things carried and for things worn in a slot, with no spell slot spent and attunement checked. Items: Wand of Magic Missiles, Circlet of Blasting (once until dawn, kept as one charge back at dawn), and 37 Spell Scrolls, one for every cantrip and level 1 spell, written by `core/tests/data/gen_spell_scrolls.py`. A scroll is read only by a creature with the spell on a class's list and is used up by the cast. Owed in part 2: the level 2 and 3 scrolls, and the ability check to read a spell above the reader's level (DC 10 + the spell's level), which needs a plain ability check that core does not have yet.
