---
type: Task
id: MON-19
title: "Data blocks of CR 2"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

The data-only SRD 5.2.1 monsters of CR 2 are not in core.

Done: every data block of CR 2 in the seed (DAT-5) landed or held with a reason, less the pilot's (MON-13) and Goblin Minion (already on `master`, its seed row only). The eight bands together are 81 blocks; the scope's count by CR for all 108 (0: 18, 1/8: 10, 1/4: 18, 1/2: 14, 1: 13, 2: 18, 3: 11, 4: 6) bounds this band from above. Senses and speeds other than walking are dropped by name with their box (B4). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-14: core #132 merged, 10 of 11 written (Awakened Tree, Berserker, Giant Boar, Giant Elk, Minotaur Skeleton, Ogre, Plesiosaurus, Polar Bear, Rhinoceros, Saber-Toothed Tiger); Ogre Zombie landed with ENG-63. Ogre's Javelin is melee only (no thrown attack) and its Greatclub not Two-Handed so the Javelin fits; no number changes. Held (B7): Allosaurus (no rider grants a follow-up Bite).

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 16, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57; the batches are serial among themselves in CR order. Size: Yan's, from the design's list; the design gives none. One row per batch PR, not one row for all bands: each batch merges on its own and its row closes with it.

Repriced 2026-12-13 (Yan): 12 blocks to write (Allosaurus, Awakened Tree, Berserker, Giant Boar, Giant Elk, Minotaur Skeleton, Ogre, Ogre Zombie, Plesiosaurus, Polar Bear, Rhinoceros, Saber-Toothed Tiger); Bandit Captain is on `master`, five are grapplers or Recharge (MON-22, MON-24), Swarm of Venomous Snakes is MON-23's. The second weakest band: charge rider (Giant Boar, Rhinoceros, Giant Elk, likely Minotaur Skeleton and Allosaurus), Bloodied triggers (Giant Boar, Berserker), Undead Fortitude (Ogre Zombie), `darkvision_90` (Giant Elk): 6 or 7 of 12. Size stays M if they are held (B7). Waits on MON-18; for the gaps, on Stas's answer (ENG-57 Status).

2026-12-13 (Stas's card 20:58Z, ENG-63): the gaps wait on ENG-63's parts, not B7: charge rider (Giant Boar, Rhinoceros, Giant Elk, Minotaur Skeleton, Allosaurus), Bloodied (Giant Boar, Berserker), Undead Fortitude (Ogre Zombie); `darkvision_90` is in core #119.
