---
type: Task
id: ENG-63
title: "Monster kit 2: parts the batches need"
pri: P1
dest: Fork
size: L
state: done
area: "2. Engine correctness (core)"
---

Core still cannot express what about 25 of the data blocks left say, read from the seed rows and the SRD text after the pilot (ENG-57's Status): a charge rider, a save action with no attack roll, Bloodied triggers, uses per day, Undead Fortitude, a drain on Hit Point maximum or Strength, Magic Resistance. Without them those blocks are held under B7.

Done: one core PR per part, each with at least one block that needed it landing as JSON, checked against the SRD 5.2.1 text (`/mnt/project-files/dnd-wiki/wiki/monsters/<name>.md`); the other blocks that need a part land with their batch after it. Six parts:

1. Charge rider: extra damage or a save when the attacker moved 20+ feet straight toward the target this turn (Goat, held in MON-14, lands with it; Elk, Boar, Giant Goat, Giant Boar, Giant Elk, Rhinoceros, Elephant, likely Minotaur Skeleton and Allosaurus).
2. A save action with no attack roll, on one target or an emanation, and on death (Satyr's Mockery, Dretch's Fetid Cloud, Magmin's Death Burst, Wight's Life Drain, Elephant's Trample; MON-24's breaths and webs, MON-23's Dreadful Glare); a check or save DC carried by the block (Bearded Devil's infernal wound).
3. Bloodied triggers and Rampage (Boar's and Giant Boar's Bloodied Fury, Berserker's Bloodied Frenzy, Rampage on Gnoll Warrior and Giant Hyena).
4. X/Day uses and Magic Resistance (Dretch, Gnoll Warrior, Giant Hyena, Quasit; Magic Resistance on Satyr, Bearded Devil, Quasit).
5. Undead Fortitude (Zombie, Ogre Zombie).
6. A drain on Hit Point maximum or Strength (Wight, Shadow).

Left out, the blocks held under B7 with the reason: Shrieker Fungus's Shriek (a reaction to a creature or Bright Light within 30 feet whose only result is a sound heard 300 feet off; core has no hearing or alert for it to change, so a part would buy no rule), Sahuagin Warrior's Blood Frenzy and Vampire Familiar's Vampiric Connection unless a part above covers them. In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; each core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-13: all six parts merged, each with a block checked against the SRD 5.2.1 text. 1 charge rider + Goat (core #123); 2 save action on one target or an emanation + Dretch, seed save damage (core #124; the on-death trigger for Magmin is not built, that block stays with its batch); 3 Bloodied + Rampage + Boar (core #125); 4 1/Day (action cooldown `long_rest`) + Magic Resistance + Giant Hyena, Gnoll Warrior, Satyr (core #126; X/Day above 1 not built, a test guards it); 5 Undead Fortitude + Zombie, Ogre Zombie (core #127); 6 drain riders (`ability_drain`, `hit_point_maximum_drain`, the maximum back on a Long Rest) + Shadow (core #128). Specter's Life Drain is built and tested but the Specter is not in the box, so no block. Wight waits on its batch: its Life Drain is checked there against parts 2 and 6. CR 1/4 to 1 blocks landed early with their part (Dretch, Boar, Giant Hyena, Gnoll Warrior, Satyr, Zombie, Shadow; Ogre Zombie CR 2): their batches count them as landed.

todo. Filed 2026-12-13 on Stas's decision card (2026-12-13 20:58Z, option «Второй набор частей до MON-16»): the blocks that lack a part get a second kit ahead of MON-16 instead of being held under B7. Parts from ENG-57's Status (Yan, 2026-12-13, table #748); `darkvision_90` is already in core #119. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57 (done); serial with the core lane, ahead of MON-16. Size: Yan's, L: six core PRs, each XS to S; the box goes from 27 PRs to 33 (28 core, 5 table).
