---
type: Task
id: API-88
title: "Pin for the last four trades and the spells"
pri: P1
dest: Ours
size: S
state: done
---

Bard, Druid, Monk, Rogue and the spell batches need their core at the pin.

Done: the pin moved to a `master` that holds CHR-24 to CHR-27, ENG-86 and DAT-7 to DAT-11; a Monk fixture (a pool cost, Deflect Attacks, a redirect).

Lowest layer (decision 0080): a test with no model (table); exit rows 2 and 7.

## Status

done 2026-12-26: `contract/fixtures/monk.jsonl` has the pool cost, Deflect Attacks and the redirect (CON-112's first PR). Before it, partial 2026-12-25: the four trades are pinned since table #973, and the spells by the PR that closes DAT-7 to DAT-11.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 36, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CHR-24 to CHR-27, ENG-86, DAT-7 to DAT-11.
