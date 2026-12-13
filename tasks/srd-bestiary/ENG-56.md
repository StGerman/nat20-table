---
type: Task
id: ENG-56
title: "Condition immunity in core (I1, I2)"
pri: P1
dest: Fork
size: S
state: done
area: "2. Engine correctness (core)"
---

Core does not refuse a condition to a creature whose block lists it as immune.

Done (design §5 I1, I2): an `effect.condition.<word>` is never added to a creature whose block lists `<word>`, from any source, and the rest of the action still applies; immunity is by word, so a block may list a word core has no effect for yet and it holds from the day that effect exists; Exhaustion immunity accepted as a word and not enforced (PROGRESS.md note). In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-13: core #114 merged (2026-12-13 19:36Z). `condition_immunities` words on a block, checked in `add_effect_template`; Exhaustion accepted as a word, not enforced. On the table when API-70 pins it.

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 2, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: DAT-5. Size: Yan's, from the design's list; the design gives none.
