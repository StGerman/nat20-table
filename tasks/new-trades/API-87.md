---
type: Task
id: API-87
title: "Content lock: the first four new trades open"
pri: P1
dest: Ours
size: S
state: done
---

The book shows a trade once its parts are at the lock (H1).

Done: `content.lock` moved to the studio commit of CHR-28; T7.

Lowest layer (decision 0080): a test with no model (table); exit row 4.

## Status

done 2026-12-26: `content.lock` moved to studio 0a744936, which holds all eight new templates at once, so the arrivals book offers all twelve trades: four first, eight more under "None of these" (H1).

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 35, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CON-113, CHR-28.
