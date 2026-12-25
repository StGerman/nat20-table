---
type: Task
id: CHR-21
title: "Sorcerer, levels 1 to 4, with Draconic Sorcery (pilot)"
pri: P1
dest: Fork
size: M
state: done
---

Core has no Sorcerer. The second pilot class.

Done: the Sorcerer and Draconic Sorcery by SRD 5.2.1 (K1 to K3); the subclass spells that obey (Command) narrated as Command is today.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-25 by core #229 (fork master 98ac115). The next table pin brings it.
- **Carried:**
  - Spellcasting: Charisma, full caster, known spells, one replaced at each level.
  - Innate Sorcery: Advantage on spell attack rolls for 1 minute, twice a Long Rest.
  - Font of Magic: Sorcery Points. `convert_spell_slot_<level>` turns a slot into points with no action. `create_spell_slot_<level>` turns points back into a spent slot with a Bonus Action. One Lua script serves both.
  - Draconic Resilience: Hit Points, and an unarmoured AC of 10 + Dexterity + Charisma.
  - Draconic Spells: Command is always prepared.
  - The Ability Score Improvement.
  - Tests: `core/tests/class_sorcerer.rs`. K1 and K2 build the Sorcerer to level 4.
- **Rust it needed:** none.
- **Dropped:**
  - To ENG-84: Innate Sorcery's +1 to the spell save DC, and a created slot above the maximum.
  - To ENG-85: Metamagic.
  - To the spell batches: Alter Self (DAT-11), Chromatic Orb (DAT-8) and Dragon's Breath (DAT-9). The PR that lands each one adds it to `subclasses/sorcerer/draconic_sorcery.json` at level 3, and takes it out of the account's dropped clause.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 13, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-6.
