---
type: Task
id: MON-17
title: "Data blocks of CR 1/2"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

The data-only SRD 5.2.1 monsters of CR 1/2 are not in core.

Done: every data block of CR 1/2 in the seed (DAT-5) landed or held with a reason, less the pilot's (MON-13) and Goblin Minion (already on `master`, its seed row only). The eight bands together are 81 blocks; the scope's count by CR for all 108 (0: 18, 1/8: 10, 1/4: 18, 1/2: 14, 1: 13, 2: 18, 3: 11, 4: 6) bounds this band from above. Senses and speeds other than walking are dropped by name with their box (B4). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-14: core #130 merged, 8 of 10 written (Black Bear, Giant Goat, Hobgoblin Warrior, Sahuagin Warrior, Scout, Tough, Warhorse, Warhorse Skeleton); Gnoll Warrior, Satyr, Shadow landed with ENG-63. Sahuagin Warrior's Blood Frenzy dropped (long-tail: no "not at full HP" condition). Held (B7): Magmin (no on-death trigger, no Burning), Worg (next attack has Advantage exists only as Guiding Bolt's script).

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 14, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57; the batches are serial among themselves in CR order. Size: Yan's, from the design's list; the design gives none. One row per batch PR, not one row for all bands: each batch merges on its own and its row closes with it.

Repriced 2026-12-13 (Yan): 13 blocks to write (Black Bear, Giant Goat, Gnoll Warrior, Hobgoblin Warrior, Magmin, Sahuagin Warrior, Satyr, Scout, Shadow, Tough, Warhorse, Warhorse Skeleton, Worg); Ape is MON-24's, Crocodile MON-22's. The weakest band: 4 or 5 of 13 need a part the kit lacks: Rampage and X/Day (Gnoll Warrior), a save action and on-death trigger (Magmin's Death Burst), a save action and Magic Resistance (Satyr), Strength drain (Shadow; its Shadow Stealth is Hide, out of scope), and likely the charge rider (Giant Goat). Sahuagin Warrior's Blood Frenzy (advantage against a damaged target) is a further likely gap; its swim parts are dropped with water. Scout and Black Bear fit named Multiattack. Size stays M if the gaps are held (B7). Waits on MON-16; for the gaps, on Stas's answer (ENG-57 Status).

2026-12-13 (Stas's card 20:58Z, ENG-63): the gaps wait on ENG-63's parts, not B7: Bloodied/Rampage and X/Day (Gnoll Warrior), save action (Magmin, Satyr), Magic Resistance (Satyr), drain (Shadow), charge rider (Giant Goat). Sahuagin Warrior's Blood Frenzy is not in ENG-63: dropped by name or held.
