---
type: Task
id: ITM-17
title: "A5E-only magic items with a rule core has: batch B, 25 items"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Done: the magic items DAT-12 sorts into batch B (`srd-coverage/a5e-vs-srd521/a5e-only-items-sorted-2026-12-25.csv` in the shared files), played by rules core already has (saves, conditions, charges, item spells, light, temporary HP, a reroll, a melee rider), each rewritten to 2024 terms with the A5E notice line and an account. Three wait on a reading of their full text first (Flask of Inebriation, Inspiring Pahu, Perfume Vile). Lowest layer: a test with no model (core).

## Status

done 2026-12-25: 22 of the 25, in core #224 (Cunning Tools, Jarred Brain, Maternal Cameo, Preserved Imp's Head, Restorative Ointment, Stick Awl, Tailored Suit of Armor, Wand of Elocution, Wood Woad Amulet, and the Cantrip Wand family, one wand per cantrip), core #225 (Enchanted Music Sheet, Flask of Inebriation, Inspiring Pahu, Lucky Halfling Foot, Satyr Boots, Spindle of Spinning, Unliving Rune) and core #226 (Box of Bees, Bubble Wand, Draconic Diorama, Figurine of Shared Affliction, Luminescent Gum), pinned here. `core/tests/a5e_magic_item_seed.rs` checks every item against the seed and its account. New small rules: a tool's `proficient` and `check_bonus`, a save against Frightened, a charge count regained at dawn, an action that destroys its item, a light that raises the light around it one step, and damage dealt from a script. Rewrites: an expertise die is 1d4; dusk is dawn; five expertise dice are Advantage; the ointment's doses are one item each, used as a Bonus Action; the spindle's 2d4 hours are 5; the figurine's minute lasts until a rest. The other three move: the Ivory Knights (the Message cantrip) and the Skeleton Key (the Knock spell) to ITM-19, the Perfume Vile (zones) to ITM-15.
