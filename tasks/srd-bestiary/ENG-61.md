---
type: Task
id: ENG-61
title: "Swarms in core, with the Swarm of Rats"
pri: P1
dest: Fork
size: M
state: done
area: "2. Engine correctness (core)"
---

Core has no swarm rules.

Done (design §5 S1, S3, S4): a swarm may end its move in another creature's space and another in its; it regains no HP and gains no Temporary HP; its attack deals its lower dice while Bloodied. Proved by the Swarm of Rats. Left out with a PROGRESS.md note: S2 through a Tiny opening (Walls and cover). If S1 costs more than a test and a flag it is dropped with a note like S2 and the swarms still land (design §13 risk 4). In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-14: core #137 merged (swarms, with the Swarm of Rats), pinned by API-70. S2 is left out.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 8, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-56, ENG-57. Size: Yan's, from the design's list; the design gives none.
