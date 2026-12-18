---
type: Task
id: MON-16
title: "Data blocks of CR 1/4"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

The data-only SRD 5.2.1 monsters of CR 1/4 are not in core.

Done: every data block of CR 1/4 in the seed (DAT-5) landed or held with a reason, less the pilot's (MON-13) and Goblin Minion (already on `master`, its seed row only). The eight bands together are 81 blocks; the scope's count by CR for all 108 (0: 18, 1/8: 10, 1/4: 18, 1/2: 14, 1: 13, 2: 18, 3: 11, 4: 6) bounds this band from above. Senses and speeds other than walking are dropped by name with their box (B4). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

2026-12-18: Giant Frog, held in the seed until now, landed in core #159 at Stas's ask (2026-12-18), pinned by this PR (MON-14's note).

done 2026-12-14: core #129 merged, 9 of 10 written (Axe Beak, Elk, Giant Badger, Giant Centipede, Giant Lizard, Giant Venomous Snake, Grimlock, Panther, Riding Horse); Boar, Dretch, Zombie landed with ENG-63. Held (B7): Violet Fungus (Rotting Touch +2 for a flat 1d8; core has no fixed attack bonus).

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 13, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57; the batches are serial among themselves in CR order. Size: Yan's, from the design's list; the design gives none. One row per batch PR, not one row for all bands: each batch merges on its own and its row closes with it.

Repriced 2026-12-13 (Yan): 13 blocks to write (Axe Beak, Boar, Dretch, Elk, Giant Badger, Giant Centipede, Giant Lizard, Giant Venomous Snake, Grimlock, Panther, Riding Horse, Violet Fungus, Zombie); Giant Wolf Spider and Goblin Warrior are on `master`, Draft Horse with the 11, Giant Frog held in the seed, Blink Dog, Constrictor Snake and Swarm of Rats are rule rows. 4 of 13 need a part the kit lacks: charge rider (Elk, Boar), Bloodied Fury (Boar), X/Day save action (Dretch), Undead Fortitude (Zombie); Violet Fungus fits named Multiattack. Size stays M if those 4 are held (B7); with the parts in core first it stays M here and the parts are priced on their own row. Waits on ENG-57 part 3 and MON-15; for those 4, on Stas's answer on the missing parts (ENG-57 Status).

2026-12-13 (Stas's card 20:58Z, ENG-63): the 4 wait on ENG-63's parts, not B7: charge rider (Elk, Boar), Bloodied (Boar), X/Day and save action (Dretch), Undead Fortitude (Zombie). Waits on ENG-63.
