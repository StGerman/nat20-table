---
type: Task
id: ENG-59
title: "Frightened in core, with the Lion"
pri: P1
dest: Fork
size: M
state: done
area: "2. Engine correctness (core)"
---

Core has no Frightened condition.

Done (design §5 Fr1 to Fr3): Disadvantage on ability checks and attack rolls while the source is alive and in the same fight (stands in for line of sight until vision, PROGRESS.md says so); a willing move that comes closer to the source is refused with `condition_prevents` and spends nothing, forced movement is not; it ends at the boundary its source states or on the block's repeated save. Proved by the Lion (Roar). In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-14: core #135 merged (Frightened, with the Lion); a movement toward the source of fear is refused (`MovementError::ConditionPrevents`, the table's `condition_prevents`, pinned by API-70). The Lion's "can replace one attack" in its Multiattack is not modelled.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 6, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57. Vision is now in core (ENG-54, core #108, pinned by table #730). Stas 2026-12-18: monster Darkvision uses core vision (yes); core #159 checked that a block's darkvision effect sets the same component species use and `systems::vision` reads it, with tests (every block's darkvision matches its seed row; in Darkness the Basilisk sees and the Mule doesn't). Frightened's check stays geometric line of sight, as the SRD says. Size: Yan's, from the design's list; the design gives none.
