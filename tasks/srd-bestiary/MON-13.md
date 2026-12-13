---
type: Task
id: MON-13
title: "Pilot blocks: Rat, Skeleton, Brown Bear, Ghoul, Bandit Captain, Giant Wolf Spider"
pri: P1
dest: Fork
size: M
state: todo
area: "3. Monsters (E2, E3)"
---

Nobody knows yet how many of the 88 "data" blocks core can express as JSON only (design §13 risk 1).

Done: the six pilot blocks, one per part, under B1 to B7; the PR body reports "n of 6 merged as JSON only". Under 4 of 6, Yan reprices the batches before MON-14 opens. A block that needs a part core lacks goes to ENG-57 first or is held. Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 3, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-56. Size: Yan's, from the design's list; the design gives none.
