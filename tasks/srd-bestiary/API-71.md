---
type: Task
id: API-71
title: "Closing pin of the bestiary, T3's count floor at the landed number"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Done: the table pins `master`'s head after the last block batch, listing every core PR between the revs; T3's count floor set to the landed number n; the PR reports "landed n, held m" with the reasons (exit row 3). Closes the milestone when its exit rows hold.

Lowest layer (decision 0080): a test with no model (table); exit rows 3 and 4.

## Status

todo. 2026-12-13: an interim pin (`table: Pin core after the CR 0 blocks and the modifier fix`, core b8963a5 to 8b97fce) carries the batch so far, core #110 to #120 (ENG-56, ENG-57, MON-13, MON-14's two PRs, DAT-5); this row's own pin and tests still to come. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 25, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: MON-14 to MON-24, API-70, CON-71, MON-25 (the table lane is serial). Size: Yan's, from the design's list; the design gives none.
