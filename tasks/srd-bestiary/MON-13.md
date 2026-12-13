---
type: Task
id: MON-13
title: "Pilot blocks: Rat, Skeleton, Brown Bear, Ghoul, Bandit Captain, Giant Wolf Spider"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

Nobody knows yet how many of the 88 "data" blocks core can express as JSON only (design §13 risk 1).

Done: the six pilot blocks, one per part, under B1 to B7; the PR body reports "n of 6 merged as JSON only". Under 4 of 6, Yan reprices the batches before MON-14 opens. A block that needs a part core lacks goes to ENG-57 first or is held. Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-13: core #115 merged (2026-12-13 19:38Z). Pilot: 3 of 6 merged as JSON only (Skeleton, Bandit Captain, Giant Wolf Spider); Rat, Brown Bear and Ghoul went to ENG-57 and land there. Under the 4-of-6 trigger, so MON-14 to MON-24 were repriced on 2026-12-13 (their Status). Also found: core's shortsword was Slashing, fixed to Piercing in #115 with a KNOWN-UPSTREAM-BUGS row. Lesson for every batch: a block's wording is checked against the SRD 5.2.1 text (the project wiki's `monsters/<name>.md`), never written from memory; one from-memory wording was wrong. `core/tests/srd_bestiary_pilot.rs` compares each attack's to-hit, damage dice and type and each save DC with the seed, and fails on a seed row whose escape, check or spell DCs its block does not carry yet.

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 3, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-56. Size: Yan's, from the design's list; the design gives none.
