---
type: Task
id: CON-71
title: "Who laid a condition on the wire: `condition_added.by` and `condition_sources`"
pri: P1
dest: Ours
size: M
state: done
area: "1. API contract and server (E1 follow-ups)"
---

Today the record does not say who holds, frightens or charms whom.

Done (design §7, under Rule 1 in one PR): `condition_added.by: Option<Handle>`; `condition_sources: Vec<ConditionSource>` on `CreatureFull`, `CreatureObserved` and `Sheet`, left out when empty; `RollKind::Recharge`, DM only; `contract/protocol.md` visibility rows and the DM-only rule for `recharge` rolls; the Giant Crab fixture (`by`, Escape with its two variants, a failed and a passed escape, `condition_removed`) and a fixture with a recharge roll in DM view only; CHANGELOG line, `npm run gen`, then the server. Filled for Grappled, Frightened and Charmed (T4, T5).

Lowest layer (decision 0080): a test with no model (table): fixture replay and the visibility scan; exit row 5.

## Status

done (2026-12-14, branch `table/srd-bestiary-con-71-recharge-fixture`). Fixture `recharge.jsonl` on the new test scene `hound_yard`, seed 5: the Hell Hound (core pin faca608) spends its Fire Breath, a 15-foot Cone the wire offers with a `creature` aim, and at the start of its next turn the engine's `recharge` roll (r18, 1d6 vs 5, failure) is in the DM's `events` and absent from Bren's `end_turn` and `events` over the same span; the breath is then not among the hound's options. Engine contract unchanged (CHANGELOG line). The adapter test on `blink_glade` stays, since the Blink Dog's Teleport still has no wire shape.

partial (2026-12-14, branch `table/srd-bestiary-con-71-condition-sources`, stacked on table #757's core pin 5972772). Done under Rule 1, contract 1.0.0-dev.84: `condition_added.by`, `ConditionSource` and `condition_sources` on `CreatureFull`, `CreatureObserved` and `Sheet`, `RollKind::Recharge`; protocol §5 rows, §6 sentences (`by` logged with the condition, `recharge` DM only as the world `table` roll); the CHANGELOG line and `xtask gen`; the server: `adapter::conditions::sources_of` reads each Grappled, Frightened and Charmed instance's applier (the grappler, core's Frightened source, the charmer), `condition_added.by` and state and sheet carry it, and core's `RechargeRolled` becomes a DM-only `recharge` roll with a session id. Fixture `grapple.jsonl` (scene `crab_shore`): the Giant Crab's grapple with `by`, Escape with both variants, a failed and a passed escape, `condition_removed`. The visibility scan flags a `recharge` roll in any player view; `by` alone is no longer a hidden key. Open: the recharge fixture. The wire does not offer the Blink Dog's Teleport, because its `actor` area shape has no wire shape and `legal_actions` skips the option (a teleport needs a point aim that catches no creature), so no fixture can spend it. Until a task brings teleports to the wire, the adapter test `a_recharge_roll_is_logged_dm_only_after_the_monsters_turn_start` (scene `blink_glade`) spends it in the engine and checks the DM-only roll right after the dog's `turn_start`. Frightened and Charmed take `by` through the same `sources_of`; as the design asks, only the grapple has a fixture.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 23, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: API-70. Size: Yan's, from the design's list; the design gives none.
