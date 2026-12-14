---
type: Task
id: API-70
title: "Pin core after the bestiary's rules, with tests T2 and T3"
pri: P1
dest: Ours
size: S
state: done
area: "1. API contract and server (E1 follow-ups)"
---

Done: the table pins `master`'s head once ENG-56 and ENG-58 to ENG-62 have merged, listing every core PR between the two revs (Rule 5, its own PR); two table tests: T2, every `effect.condition.<word>` in the pinned registry is a contract `Condition` or an Exhaustion level; T3, every block in the pinned registry spawns through the scene file's short id.

Lowest layer (decision 0080): a test with no model (table); exit row 5's T2.

## Status

done 2026-12-14: the table pins core `master` at 5972772 (from 6d53031), and the two tests pass: T2 (`every_registry_condition_is_a_contract_condition_or_an_exhaustion_level`, `adapter/conditions.rs`: 16 condition effects, each a contract `Condition` or `exhaustion_1` to `exhaustion_6`) and T3 (`every_registry_block_spawns_through_its_scene_id`, `adapter/monster.rs`: all 96 blocks spawn through their short id; floor 90 until PR 25 sets the box's). Core PRs since this row's baseline (the interim pin to 8b97fce): #121 (ENG-58 Grappled), #122 (MON-15 CR 1/8), #123 to #128 (ENG-63: charge rider, save action, Bloodied, uses and Magic Resistance, Undead Fortitude, drain), #129 to #134 (MON-16 to MON-21, CR 1/4 to CR 4), #135 (ENG-59 Frightened), #136 (ENG-60 Charmed), #137 (ENG-61 swarms), #138 (ENG-62 Recharge); #121 to #134 were pinned by table #755 and #756, #135 to #138 by this row. The adapter maps core's new `MovementError::ConditionPrevents` to `condition_prevents` and `EntityFilter::NotCharmer` to `invalid_target`, no contract change; core's `RechargeRolled`, `AbilityScoreDecreased` and `HitPointMaximumDecreased` events stay unmapped until CON-71 and a later row give them a wire home.

todo. 2026-12-13: an interim pin (`table: Pin core after the CR 0 blocks and the modifier fix`, core b8963a5 to 8b97fce) carries the batch so far, core #110 to #120 (ENG-56, ENG-57, MON-13, MON-14's two PRs, DAT-5); this row's own pin and tests still to come. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 22, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-56, ENG-58, ENG-59, ENG-60, ENG-61, ENG-62. Size: Yan's, from the design's list; the design gives none.
