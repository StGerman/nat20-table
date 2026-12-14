---
type: Task
id: ENG-60
title: "Charmed in core, with the Pirate"
pri: P1
dest: Fork
size: S
state: done
area: "2. Engine correctness (core)"
---

Core has no Charmed condition.

Done (design §5 C1, Fr3): the charmer is not a valid target for the charmed creature's attacks and damaging actions (`invalid_target`); it ends at its source's stated boundary or repeated save. Proved by the Pirate (Enthralling Panache). Left out with a PROGRESS.md note: C2 Social Advantage, to the box that lands Charm Person. In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-14: core #136 merged (Charmed, with the Pirate); an attack on the charmer is refused (`EntityFilter::NotCharmer`, the table's `invalid_target`, pinned by API-70). C2 is left out; the Pirate's "can replace one attack" in its Multiattack is not modelled.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 7, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57. Size: Yan's, from the design's list; the design gives none.
