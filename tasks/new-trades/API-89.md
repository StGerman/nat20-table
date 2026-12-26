---
type: Task
id: API-89
title: "Content lock: twelve trades, and three live scenes"
pri: P1
dest: Ours
size: M
state: partial
---

The last four trades open, and the new rules are seen once at a live table.

Done: `content.lock` moved to CHR-29's commit; T7; three all-AI live scenes in the PR body: a Druid who takes a form, a Bard whose die is rolled out of a fight, a Hunter at level 3 with her mark on a foe; Dina's check has no flag of a new rule and the leak scan is clean.

Lowest layer (decision 0080): a live run smaller than a full run; exit rows 4 and 9.

## Status

partial 2026-12-26: the lock holds all twelve trades (API-87). The three live scenes are left.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 39, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CON-114, CHR-29.
