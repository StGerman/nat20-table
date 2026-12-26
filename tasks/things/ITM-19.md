---
type: Task
id: ITM-19
title: "A5E-only magic items that cast New trades' spells: batch D, 4 items, 2 from batch B, and 6 uses from batch C"
pri: P1
dest: Fork
size: S
state: done
area: "2. Items"
---

Done: the four magic items DAT-12 sorts into batch D, and two from batch B (`srd-coverage/a5e-vs-srd521/a5e-only-items-sorted-2026-12-25.csv` in the shared files): Contract of Indentured Service (unseen servant), Fire Charm (lesser restoration, protection from energy), Focusing Eye (detect thoughts), Perfect Disguise (disguise self), and from ITM-17 the Ivory Knights (message) and the Skeleton Key (knock), cast through item spells once those spells are in core. The uses ITM-18 left out for the same reason land here too: smashing the Clockwork Calendar (haste), tearing a page from the Family Scrapbook (any level 1 spell), the Friendly Joybuzzer's shock (shocking grasp), snapping the Glasses of Rodentius (charm monster), the Wand of the Scribe's illusory script, and speak with dead behind the Skull Liqueur, told until then. Lowest layer: a test with no model (core).

## Status

done 2026-12-26: the six items, the Joybuzzer's shock, the Scrapbook's page and the Wand of the Scribe's Illusory Script (a Bard may attune to it) in core #275, pinned here; `core/tests/a5e_item_spells.rs` plays each. The shock found that Great Weapon Fighting raised its dice and never the damage: core #274, pinned here too. New small rule: a spell attack with the highest of Intelligence, Wisdom and Charisma. Not offered, for want of a spell of level 3 or 4 in core: the Clockwork Calendar's Haste, the Glasses of Rodentius' Charm Monster, the Fire Charm's Protection from Energy and the Focusing Eye's Clairvoyance. Speak with Dead behind the Skull Liqueur stays told. The rest left out is in ITM-15. Written 2026-12-25 from DAT-12's sort.
