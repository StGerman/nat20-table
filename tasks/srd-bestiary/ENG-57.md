---
type: Task
id: ENG-57
title: "Monster kit: each part the pilot blocks could not express"
pri: P1
dest: Fork
size: M
state: todo
area: "2. Engine correctness (core)"
---

What MON-13 shows core cannot express in JSON (expected: a Multiattack over two named attacks, a rider bound to one of several attacks).

Done: each such part in core, one PR per part if a part needs Rust, each with the pilot block that needed it now landing as JSON. The row stays partial until the last part merges; its Status lists each part and its PR. If the pilot needs no part, this row closes as wont-do with MON-13's report as the reason. In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core).

## Status

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 4, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: MON-13. Size: Yan's, from the design's list; the design gives none. Unsized by the design: M is a placeholder until MON-13 reports.
