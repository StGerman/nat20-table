---
type: Task
id: ENG-57
title: "Monster kit: each part the pilot blocks could not express"
pri: P1
dest: Fork
size: L
state: done
area: "2. Engine correctness (core)"
---

What MON-13 shows core cannot express in JSON (expected: a Multiattack over two named attacks, a rider bound to one of several attacks).

Done: each such part in core, one PR per part if a part needs Rust, each with the pilot block that needed it now landing as JSON. The row stays partial until the last part merges; its Status lists each part and its PR. If the pilot needs no part, this row closes as wont-do with MON-13's report as the reason. In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core).

## Status

done 2026-12-13: all 3 parts merged (core #116, #117, #118); the table pins them in `table: Pin core after the CR 0 blocks and the modifier fix`.

- Part 1, named Multiattack (`multiattack` on an effect: a list of weapon and count; Brown Bear): core #116, merged 2026-12-13 19:48Z.
- Part 2, `attack_rider` (weapon, optional save ability and DC, `max_size`, `unless_creature_types`, `unless_species`, effect, lifetime; Ghoul, Brown Bear's Claw Prone, Bandit Captain fixed to 2 attacks per the SRD text): core #117, merged 2026-12-13 20:06Z.
- Part 3, flat weapon damage (`DamageAmount`), Agile as a permanent `free_movement: 1.0`, `darkvision_30`; Rat: core #118, merged 2026-12-13. All six pilot blocks are on `master`.

Darkvision is now carried by effects (`effect.senses.darkvision_60`, `darkvision_30`; `darkvision_120` was already there for species), no longer dropped. Size M to L (2026-12-13): three PRs where the design priced one; the box goes from 25 PRs to 27 (22 core, 5 table), which design §12 allows ("if the kit is one PR").

Parts the batches still need, read from the seed rows and the SRD text, none in this row's Done (Yan, 2026-12-13; whether they come here, to a new row or are held under B7 is Stas's call):

- charge rider, "moved 20+ feet straight toward it" (Elk, Boar, Giant Boar, Giant Elk, Rhinoceros, Elephant, and likely Giant Goat and Minotaur Skeleton);
- a save action with no attack roll, one target or an emanation (Satyr's Mockery, Dretch's Fetid Cloud, Magmin's Death Burst on death, Wight's Life Drain, Elephant's Trample; MON-24's breaths and MON-23's Dreadful Glare need it too);
- Bloodied triggers (Bloodied Fury on Boar and Giant Boar, Berserker's Bloodied Frenzy, Rampage on Gnoll Warrior and Giant Hyena);
- X/Day uses (Dretch, Gnoll Warrior, Giant Hyena; Quasit in MON-23);
- Undead Fortitude (Zombie, Ogre Zombie);
- a drain on Hit Point maximum or Strength (Wight, Shadow);
- Magic Resistance (Satyr, Bearded Devil; Quasit);
- `darkvision_90` (Jackal, Giant Elk), likely JSON only;
- the Bearded Devil's infernal wound, a check DC the pilot test makes a block carry.

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 4, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: MON-13. Size: Yan's, from the design's list; the design gives none. Unsized by the design: M is a placeholder until MON-13 reports.
