---
type: Task
id: API-70
title: "Pin core after the bestiary's rules, with tests T2 and T3"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Done: the table pins `master`'s head once ENG-56 and ENG-58 to ENG-62 have merged, listing every core PR between the two revs (Rule 5, its own PR); two table tests: T2, every `effect.condition.<word>` in the pinned registry is a contract `Condition` or an Exhaustion level; T3, every block in the pinned registry spawns through the scene file's short id.

Lowest layer (decision 0080): a test with no model (table); exit row 5's T2.

## Status

todo. 2026-12-13: an interim pin (`table: Pin core after the CR 0 blocks and the modifier fix`, core b8963a5 to 8b97fce) carries the batch so far, core #110 to #120 (ENG-56, ENG-57, MON-13, MON-14's two PRs, DAT-5); this row's own pin and tests still to come. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 22, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-56, ENG-58, ENG-59, ENG-60, ENG-61, ENG-62. Size: Yan's, from the design's list; the design gives none.
