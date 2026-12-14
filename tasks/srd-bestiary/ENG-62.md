---
type: Task
id: ENG-62
title: "Recharge in core, with one monster that needs only Recharge"
pri: P1
dest: Fork
size: M
state: done
area: "2. Engine correctness (core)"
---

Core has no Recharge (moved here from the Godmother, Stas 2026-12-12).

Done (design §5 R1): after use the action is not offered; at the start of each of the monster's turns the engine rolls 1d6, a roll with an id (Rule 4), and offers it again on X or more. Proved by one monster that needs nothing else. In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-14: core #138 merged (Recharge, proved by the Blink Dog), pinned by API-70. Its roll (`EventKind::RechargeRolled`) reaches no wire until CON-71 adds `RollKind::Recharge`.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 9, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57. Size: Yan's, from the design's list; the design gives none.
