---
type: Task
id: ITM-18
title: "A5E-only magic items the Narrator tells: batch C, 75 items"
pri: P1
dest: Fork
size: L
state: done
area: "2. Items"
---

Done: the magic items DAT-12 sorts into batch C (`srd-coverage/a5e-vs-srd521/a5e-only-items-sorted-2026-12-25.csv` in the shared files), each a narrated item by rule N1 (the use recorded, the item or charge spent), rewritten to 2024 terms with the A5E notice line and an account. Lowest layer: a test with no model (core).

## Status

done 2026-12-25: core #227, and #234 with the fixes from its review, pinned here. All 75 items are in core's `items/a5e/`, each with the A5E notice line and an account, and a seed row with `batch` "C". 58 of them have a narrated use; a use spends its charge or the item, or its account lists it as free. `core/tests/a5e_narrated_magic_items.rs` performs every use and refuses a narrated text that names a rule. Four parts are played for real: Fizzy Rocks' Thunderwave (an item spell, twelve rocks at once), the Scrap of Forbidden Text's study (+1d4 on the next skill check if it is Arcana or History), the Shoulder Dragon Brooch's breath (DC 12 Dexterity, 1d4) and the Tools of the Hidden Hand (Thieves' Tools).

Rewrites: dusk is dawn; once a day or until a Long Rest is a charge regained at dawn; Supply is a Ration; a patron token is dropped; a count rolled when found is fixed (Bottle of Fizz 25, Seeds of Necessity 5, Wand of the Scribe 3); only the Uncommon Quiver of the Hunt; the Wand of the Scribe attunes to a Wizard until the Bard comes.

A use whose only result is a rule core lacks is not offered. ITM-19 brings those that wait on New trades' spells, ITM-15 those that wait on another box. What else is left out (disease, a borrowed proficiency, bonuses tied to a creature or place core's checks can't see) is in each account.
