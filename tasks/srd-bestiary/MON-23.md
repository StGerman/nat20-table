---
type: Task
id: MON-23
title: "Mummy, Quasit, Swarm of Crawling Claws, Swarm of Venomous Snakes"
pri: P1
dest: Fork
size: S
state: done
area: "3. Monsters (E2, E3)"
---

Done: the four landed or held; the Mummy's curse dropped as `none`, its 24-hour glare immunity dropped with a note (design T1). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-14: core #140 merged, 3 of 4 landed (Quasit, Swarm of Crawling Claws, Swarm of Venomous Snakes). Held (B7): Mummy (Multiattack includes Dreadful Glare; Rotting Fist curse has no part), as the Wight.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 20, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-59, ENG-61; and the blocks lane is serial, so it opens after the batch before it (MON-21, then MON-22, MON-23, MON-24). Size: Yan's, from the design's list; the design gives none.

Repriced 2026-12-13 (Yan): Mummy's Dreadful Glare is a save action with no attack roll, a part the kit lacks (ENG-57 Status); Quasit needs X/Day uses and Magic Resistance, its Invisibility and Shape-Shift are dropped or it is held; Multiattack and condition immunities are in the kit. Size stays S. Waits on ENG-59 and ENG-61; for the glare, on Stas's answer on the missing parts.

2026-12-13 (Stas's card 20:58Z, ENG-63): Mummy's Dreadful Glare waits on ENG-63's save action, Quasit on its X/Day and Magic Resistance part.
