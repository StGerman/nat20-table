---
type: Task
id: CHR-31
title: "The Evoker's Evocation Savant: two Evocation spells into the spellbook at level 3, one more with each new level of slots"
pri: P1
dest: Fork
size: S
state: todo
---

The Wizard's Evoker in core has Potent Cantrip but not Evocation Savant, and the design's list gave the feature to no row, so the class account drops it.

Done: by SRD 5.2.1, a Wizard who takes the Evoker at level 3 adds two Wizard spells of the Evocation school, of level 2 or lower, to the spellbook for free, and one more each time they gain a new level of spell slots (K1 to K3); the account `core/tests/data/classes/wizard.test.json` carries it in `entries` instead of `dropped`.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

todo. Filed 2026-12-24: the class account in core #184 (DAT-6) found Evocation Savant given to no box; the feature is in SRD tier 1, which gates v1.0 entire (Stas, 2026-12-24 07:22Z), so it joins New trades with its own row. Lands beside CHR-23 (design §12 PR 16). Waits on: DAT-6, and the Evocation spells of levels 1 and 2 the spell batches land.

2026-12-26: core's Wizard has no spellbook wider than the spells they prepare, so two spells added "to the spellbook" would change nothing in play. It waits for that spellbook first.

2026-12-27: the book's design is `docs/design/spellbook-design.md` (Proposed, decision 0168); this row lands with its first PR once Stas accepts it.
