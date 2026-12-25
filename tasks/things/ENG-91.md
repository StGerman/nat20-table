---
type: Task
id: ENG-91
title: "Casting a spell from an item, and Spell Scrolls"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

No item can cast a spell in core today (scope §3 item 4).

Done (design PR 8, rules Cs1 and Sc1): an item's action casts a registry spell with the item's numbers or the wielder's, as the item says; a Spell Scroll casts its spell for a creature that has it on its class list and is otherwise refused. First items: Wand of Magic Missiles, Circlet of Blasting, the Spell Scroll family for the cantrips and level 1 spells on `master`. Lowest layer: a test with no model (core).

## Status

done 2026-12-24. Part 2 is core #198, pinned by the scroll pin bump: a plain ability check in core (`D20CheckKind::Ability`, built from what every check of the ability's skills shares), the 11 Spell Scrolls of levels 2 and 3 (Uncommon, 200 GP and 300 GP, save DC 13 and +5, 15 and +7 at level 3), and the reading check: a spell above the reader's highest spell slot takes a check with the casting ability against DC 10 plus the spell's level, and a failure loses the scroll with nothing cast. The table logs it as an `ability_check` roll with a rule DC. Still not modelled: an interrupted cast keeps the scroll in the SRD, and core spends it as the cast starts.

Part 1 is core #196, pinned by the Things pin bump. An item's `spells` entries cast a registry spell at a stated level, for the item's charges, with the save DC and attack bonus the item states, or else the user's: the best casting class's ability or +0, plus the Proficiency Bonus. The casts are offered for things carried and for things worn in a slot, with no spell slot spent and attunement checked. Items: Wand of Magic Missiles, Circlet of Blasting (once until dawn, kept as one charge back at dawn), and 37 Spell Scrolls, one for every cantrip and level 1 spell, written by `core/tests/data/gen_spell_scrolls.py`. A scroll is read only by a creature with the spell on a class's list and is used up by the cast.
