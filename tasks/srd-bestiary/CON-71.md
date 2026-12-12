---
type: Task
id: CON-71
title: "Who laid a condition on the wire: `condition_added.by` and `condition_sources`"
pri: P1
dest: Ours
size: M
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Today the record does not say who holds, frightens or charms whom.

Done (design §7, under Rule 1 in one PR): `condition_added.by: Option<Handle>`; `condition_sources: Vec<ConditionSource>` on `CreatureFull`, `CreatureObserved` and `Sheet`, left out when empty; `RollKind::Recharge`, DM only; `contract/protocol.md` visibility rows and the DM-only rule for `recharge` rolls; the Giant Crab fixture (`by`, Escape with its two variants, a failed and a passed escape, `condition_removed`) and a fixture with a recharge roll in DM view only; CHANGELOG line, `npm run gen`, then the server. Filled for Grappled, Frightened and Charmed (T4, T5).

Lowest layer (decision 0080): a test with no model (table): fixture replay and the visibility scan; exit row 5.

## Status

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 23, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: API-70. Size: Yan's, from the design's list; the design gives none.
