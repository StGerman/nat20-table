---
type: Task
id: DAT-6
title: "The class seed and the spell seed: the SRD's classes and spells of levels 0 to 2 as test data, and the Warlock's table fixed"
pri: P1
dest: Fork
size: M
state: todo
---

Core has no checkable list of what New trades owes. The design's rules K1 and S1 to S3 need one.

Done: the SRD 5.2.1 classes (features of levels 1 to 4 and the one subclass's level 3) and the 141 spells of levels 0 to 2 as numbers-and-names seeds under `core/tests/data/`, with the attribution file (design §15 question 11 a); an account file per class (11 b); K1 and S1 to S3 as tests; the Warlock's cantrip and prepared-spell tables fixed against the SRD (core gives 2 cantrips at level 4, the SRD 3); the brief for a class PR in the fork's `CONTRIBUTING.md`.

Lowest layer (decision 0080): a test with no model (core); exit rows 1 and 2.

## Status

todo. Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 1, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: the upstream sync (core #180, merged).
