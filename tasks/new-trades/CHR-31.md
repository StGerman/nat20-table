---
type: Task
id: CHR-31
title: "The Wizard's spellbook wider than what is ready, and the Evoker's Evocation Savant"
pri: P1
dest: Fork
size: M
state: done
---

The Wizard's Evoker in core has Potent Cantrip but not Evocation Savant, and the design's list gave the feature to no row, so the class account drops it.

Done: rules B1 to B3 of `docs/design/spellbook-design.md`: the book holds 6, 8, 10 and 12 spells at levels 1 to 4, a level asks what goes into it (`choice.spellbook`) and then what is ready (`choice.spells`), from the book; and by SRD 5.2.1, a Wizard who takes the Evoker at level 3 adds two Wizard spells of the Evocation school, of level 2 or lower, to the spellbook for free, and one more each time they gain a new level of spell slots (K1 to K3); the account `core/tests/data/classes/wizard.test.json` carries it in `entries` instead of `dropped`.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done. Filed 2026-12-24: the class account in core #184 (DAT-6) found Evocation Savant given to no box; the feature is in SRD tier 1, which gates v1.0 entire (Stas, 2026-12-24 07:22Z), so it joins New trades with its own row. Lands beside CHR-23 (design §12 PR 16). Waits on: DAT-6, and the Evocation spells of levels 1 and 2 the spell batches land.

2026-12-26: core's Wizard has no spellbook wider than the spells they prepare, so two spells added "to the spellbook" would change nothing in play. It waits for that spellbook first.

2026-12-27: the book's design is `docs/design/spellbook-design.md` (decision 0168, accepted by Stas the same day); this row is its first PR, core. Copying spells from scrolls is not part of it: its own milestone after v1.0, `tasks/spells-from-scrolls/` (Stas, the same day).

2026-12-27: done in core #286 and pinned with 47c6df23. A Codex finding on #286, that the free Evocations stay at level 2 or lower whatever slots the Wizard has, landed in core #288. The one more at each new level of slots, first at level 5, is in the class account as not built.
