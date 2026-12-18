---
type: Task
id: MON-14
title: "Data blocks of CR 0"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

The data-only SRD 5.2.1 monsters of CR 0 are not in core.

Done: every data block of CR 0 in the seed (DAT-5) landed or held with a reason, less the pilot's (MON-13) and Goblin Minion (already on `master`, its seed row only). The eight bands together are 81 blocks; the scope's count by CR for all 108 (0: 18, 1/8: 10, 1/4: 18, 1/2: 14, 1: 13, 2: 18, 3: 11, 4: 6) bounds this band from above. Senses and speeds other than walking are dropped by name with their box (B4). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

2026-12-18: Stas (2026-12-18) asked to land the last four; core #159 landed Basilisk (with Petrified), Giant Frog, Mule, Shrieker Fungus, pinned by this PR with core #160 (ENG-71). Landed 128 of 128 box rows, held 0; T3 floor 133. Shrieker Fungus is this row's; Mule is MON-15's, Giant Frog MON-16's, Basilisk MON-20's.

done 2026-12-14: 16 of 17 landed, Shrieker Fungus held under B7 with its reason (its Shriek changes no rule core has; ENG-63, ENG-68). A block held with a reason counts as accounted for (exit row 3), so the row closes with the milestone.

partial 2026-12-13: 16 of 17. Goat landed with ENG-63 part 1 (core #123, merged). Shrieker Fungus stays held (B7, ENG-63's reason); the row stays partial for that hold only.

partial 2026-12-13: 15 of 17 CR 0 blocks landed. core #119 (8 blocks) and core #120 (the ability modifier fix, flat damage without the ability modifier, Lemure and 6 blocks) merged 2026-12-13. Held (B7): Goat (needs a charge rider, "moved 20+ ft straight") and Shrieker Fungus (its only entry is the Shriek reaction). The table pins both PRs (`table: Pin core after the CR 0 blocks and the modifier fix`).

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 11, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57; the batches are serial among themselves in CR order. Size: Yan's, from the design's list; the design gives none. One row per batch PR, not one row for all bands: each batch merges on its own and its row closes with it.

Repriced 2026-12-13 (Yan; MON-13 landed 3 of 6 as JSON only): 17 blocks to write (the seed's CR 0 rows not landed; Rat lands with ENG-57 part 3). The kit covers most of them: darkvision 30 and 60 by effect, Deer's Agile by `free_movement`, condition immunities (Lemure, Shrieker Fungus), Pack Tactics as Wolf's (Baboon, Hyena). Still lacks: `darkvision_90` (Jackal; Lemure takes the existing `darkvision_120`); dropped by name with their box: blindsight, climb, swim and burrow speeds, Amphibious, Spider Climb, Web Walker, Jumper, Standing Leap, Illumination. Likely held (B7): Lemure's Hellish Restoration and Shrieker Fungus, whose only entry is the Shriek reaction. Size stays M. Waits on ENG-57 part 3 (core #118).

2026-12-13 (Stas's card 20:58Z, ENG-63): Goat waits on ENG-63's charge rider and lands with it; Shrieker Fungus stays held (B7), its Shriek changes nothing core rules (ENG-63's reason).
