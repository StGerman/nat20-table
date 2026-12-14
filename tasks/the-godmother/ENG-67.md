---
type: Task
id: ENG-67
title: "G0: the gate on fight 2, the chamber's geometry and 200 seeded fights with no model"
pri: P1
dest: Ours
size: M
state: todo
---

Design §13 G0, §14 first risk, §0 item 2; exit rows 12 and 34. The first step of the build (Stas, 2026-12-13).

Done means: the chamber's geometry as a test fixture (cocoons in reach from the entrance, the Godmother at the far end, the others between); 200 seeded fights of fight 2 with no model under at least two scripted party policies, "all on the Godmother" and "cut the children first", with and without surprise, with three and four sleepers, one Concentration spell at a time (Spiritual Weapon or Hold Person); a table that reports per policy how often every sleeper is saved, how often the fight is lost, and in which round the Godmother falls. Signals (§14): all on her saves every sleeper 9 in 10, then the line-up or places change; cut first saves every sleeper under half, then `from_round` goes up. Stas reads the table and accepts fight 2's shape, or the line-up changes. Gates MAP-54, MAP-55 and the pack's map. Lowest layer: test, no model; Stas for the reading.

## Status

todo. Filed 2026-12-13 (Yan). Waits on: ENG-62 and MON-24 (Recharge, the Giant Spider and its Web, `tasks/srd-bestiary/`; MON-24 is last in that serial lane), ENG-69 (Climb and Spider Climb, in the first table by Stas's word of 2026-12-14), ENG-64, ENG-65, ENG-66, API-72 (pin), and the server half of `held` with the warning (API-75). The level 3 party of four it fights with is a fixture; scope §2 item 8 has no level 3 pregens, so where that fixture comes from is open.

A cheaper first cut is possible: `crates/nat20-duel` already drives the engine in process through contract commands with a seed (`run_duel(seed)`, the seeded two fights of `tests/m5_fights.rs`), so a scripted party policy needs no new harness. On core today (Giant Wolf Spider, Restrained) it can report only the "all on her" half, the round she falls against round 4, and only with a stand-in for the Giant Spider block until MON-24 lands; cut first needs the Web and `held`. Whether to take that first cut is Stas's.

2026-12-14 (from the bestiary's thread): the Giant Spider and its Web are on core's `master` (core #153); the table pin that brings them in is API-78 (`tasks/srd-bestiary/`), so the wait on MON-24 is now a wait on that pin. The web is cut by attacking it (AC 10, HP 5). That is a fact for the "thread that can be cut" question (design §16 item 5), which is still decided on this row's table.
