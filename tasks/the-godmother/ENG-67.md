---
type: Task
id: ENG-67
title: "G0: the gate on fight 2, the chamber's geometry and 200 seeded fights with no model"
pri: P1
dest: Ours
size: M
state: partial
---

Design §13 G0, §14 first risk, §0 item 2; exit rows 12 and 34. The first step of the build (Stas, 2026-12-13).

Done means: the chamber's geometry as a test fixture (cocoons in reach from the entrance, the Godmother at the far end, the others between); 200 seeded fights of fight 2 with no model under at least two scripted party policies, "all on the Godmother" and "cut the children first", with and without surprise, with three and four sleepers, one Concentration spell at a time (Spiritual Weapon or Hold Person); a table that reports per policy how often every sleeper is saved, how often the fight is lost, and in which round the Godmother falls. Signals (§14): all on her saves every sleeper 9 in 10, then the line-up or places change; cut first saves every sleeper under half, then `from_round` goes up. Stas reads the table and accepts fight 2's shape, or the line-up changes. Gates MAP-54, MAP-55 and the pack's map. Lowest layer: test, no model; Stas for the reading.

## Status

partial: the first cut below is played; the gate itself is not passed. Filed 2026-12-13 (Yan). Waits on: ENG-62 and MON-24 (Recharge, the Giant Spider and its Web, `tasks/srd-bestiary/`; MON-24 is last in that serial lane), ENG-69 (Climb and Spider Climb, in the first table by Stas's word of 2026-12-14), ENG-64, ENG-65, ENG-66, API-72 (pin), and the server half of `held` with the warning (API-75). The level 3 party of four it fights with is a fixture; scope §2 item 8 has no level 3 pregens, so where that fixture comes from is open.

A cheaper first cut is possible: `crates/nat20-duel` already drives the engine in process through contract commands with a seed (`run_duel(seed)`, the seeded two fights of `tests/m5_fights.rs`), so a scripted party policy needs no new harness. On core today (Giant Wolf Spider, Restrained) it can report only the "all on her" half, the round she falls against round 4, and only with a stand-in for the Giant Spider block until MON-24 lands; cut first needs the Web and `held`. Whether to take that first cut is Stas's.

2026-12-14 (from the bestiary's thread): the Giant Spider and its Web are on core's `master` (core #153); the table pin that brings them in is API-78 (`tasks/srd-bestiary/`), so the wait on MON-24 is now a wait on that pin. The web is cut by attacking it (AC 10, HP 5). That is a fact for the "thread that can be cut" question (design §16 item 5), which is still decided on this row's table.

## First cut, 2026-12-14

Played on main's pin (core `faca608`), with no model: `cargo run --release -p nat20-duel --bin nat20-g0` (`crates/nat20-duel/src/g0.rs`, scenes `g0_road`, `g0_oak`, `g0_oak_arrival` and their `_holds` twins in `crates/nat20-api-server/data/scenes/`). About two hours on four cores.

What is the engine's: every creature and roll, the monsters' scripted policy, the Giant Spider's Web and the cut out of it, the round-3 arrival, the surprise, the fight's end when the Godmother is down (`leader_down`). The party is level 3 by the engine's own road: the four level 2 pregens are paid 600 XP each by a fight the other side runs from (`g0_road`), level up with the engine's recommended picks and take a short rest. So the level 3 fixture this row asked about needs no new pregens.

What is a stand-in, and so what this table is not:

- The cocoons and their count are the harness's, since `held` is not built (API-75). A cutter who stands at a cocoon and gives up the turn's action has cut once; one cut frees a sleeper, or two in the rows that say so (the real web has AC 10 and 5 Hit Points). From the end of round 4, while the Godmother is conscious, the first sleeper still held dies each round.
- Nell is a plain Cultist: core has no Cultist Fanatic, so no Hold Person, Command or Spiritual Weapon. The real fight is heavier than these rows.
- The Godmother stays on the floor (Climb is ENG-69). "Comes" is the engine's scripted policy, which walks her to the company in round 1, so the chamber's depth lasts one turn. "Holds the far wall" is the harness playing her turns through the engine's options: she never moves, webs the nearest of the company when the Web is ready, else bites what is in reach.
- The party's script is plain: no level 2 spell and no subclass feature is used, the Cleric keeps slots for healing, and it walks through Opportunity Attacks. "All on the Godmother" strikes her when in reach, walks toward her otherwise. "Cut first" has the Cleric and the Wizard cut until no web stands while the Fighter and the Barbarian go for her. A lost fight counts as no sleeper saved.
- The fight ends at the next party turn after she falls, not at that turn's end (the engine taking the surrender is API-67), and the two that arrive are not in the surrender list (the engine refuses a creature that is not a participant).

Seeds 1 to 200, 200 fights a row. The count starts at the end of round 4.

| The Godmother | Policy | Cut costs | Arrival | Surprise | Sleepers | Every sleeper saved | Fight lost | She falls before the count | Round she falls (median) | Sleepers saved (mean) | Party down at the end (mean) | Turns spent in a web (mean) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| comes (engine's policy) | all on the Godmother | - | no | no | 3 | 59 (30%) | 51 (26%) | 59 (30%) | 5 | 1.2 | 1.6 | 2.6 |
| comes (engine's policy) | all on the Godmother | - | no | no | 4 | 59 (30%) | 51 (26%) | 59 (30%) | 5 | 1.8 | 1.6 | 2.6 |
| comes (engine's policy) | all on the Godmother | - | no | yes | 3 | 67 (34%) | 35 (18%) | 67 (34%) | 5 | 1.4 | 1.5 | 2.6 |
| comes (engine's policy) | all on the Godmother | - | no | yes | 4 | 67 (34%) | 35 (18%) | 67 (34%) | 5 | 2.0 | 1.5 | 2.6 |
| comes (engine's policy) | all on the Godmother | - | yes | no | 3 | 61 (30%) | 78 (39%) | 61 (30%) | 5 | 1.2 | 2.1 | 2.3 |
| comes (engine's policy) | all on the Godmother | - | yes | no | 4 | 61 (30%) | 78 (39%) | 61 (30%) | 5 | 1.7 | 2.1 | 2.3 |
| comes (engine's policy) | all on the Godmother | - | yes | yes | 3 | 69 (34%) | 59 (30%) | 69 (34%) | 5 | 1.4 | 1.8 | 2.4 |
| comes (engine's policy) | all on the Godmother | - | yes | yes | 4 | 69 (34%) | 59 (30%) | 69 (34%) | 5 | 2.0 | 1.8 | 2.4 |
| comes (engine's policy) | cut first | 1 a cocoon | no | no | 3 | 142 (71%) | 57 (28%) | 72 (36%) | 4 | 2.1 | 1.8 | 2.5 |
| comes (engine's policy) | cut first | 1 a cocoon | no | no | 4 | 124 (62%) | 71 (36%) | 58 (29%) | 5 | 2.5 | 2.2 | 2.5 |
| comes (engine's policy) | cut first | 1 a cocoon | no | yes | 3 | 142 (71%) | 58 (29%) | 75 (38%) | 4 | 2.1 | 1.9 | 2.5 |
| comes (engine's policy) | cut first | 1 a cocoon | no | yes | 4 | 116 (58%) | 84 (42%) | 56 (28%) | 5 | 2.3 | 2.3 | 2.5 |
| comes (engine's policy) | cut first | 1 a cocoon | yes | no | 3 | 92 (46%) | 108 (54%) | 58 (29%) | 4 | 1.4 | 2.6 | 2.1 |
| comes (engine's policy) | cut first | 1 a cocoon | yes | no | 4 | 86 (43%) | 113 (56%) | 47 (24%) | 4 | 1.7 | 2.9 | 2.2 |
| comes (engine's policy) | cut first | 1 a cocoon | yes | yes | 3 | 98 (49%) | 102 (51%) | 60 (30%) | 4 | 1.5 | 2.7 | 2.2 |
| comes (engine's policy) | cut first | 1 a cocoon | yes | yes | 4 | 78 (39%) | 122 (61%) | 48 (24%) | 4 | 1.6 | 3.0 | 2.1 |
| comes (engine's policy) | cut first | 2 a cocoon | no | no | 4 | 66 (33%) | 105 (52%) | 45 (22%) | 5 | 1.7 | 2.6 | 2.5 |
| comes (engine's policy) | cut first | 2 a cocoon | yes | no | 4 | 46 (23%) | 142 (71%) | 40 (20%) | 4 | 1.1 | 3.2 | 2.2 |
| holds the far wall | all on the Godmother | - | no | no | 3 | 59 (30%) | 76 (38%) | 59 (30%) | 5 | 1.2 | 1.9 | 2.5 |
| holds the far wall | all on the Godmother | - | no | no | 4 | 59 (30%) | 76 (38%) | 59 (30%) | 5 | 1.7 | 1.9 | 2.5 |
| holds the far wall | all on the Godmother | - | no | yes | 3 | 58 (29%) | 74 (37%) | 58 (29%) | 5 | 1.1 | 1.7 | 2.4 |
| holds the far wall | all on the Godmother | - | no | yes | 4 | 58 (29%) | 74 (37%) | 58 (29%) | 5 | 1.7 | 1.7 | 2.4 |
| holds the far wall | all on the Godmother | - | yes | no | 3 | 53 (26%) | 97 (48%) | 53 (26%) | 4 | 1.0 | 2.5 | 2.2 |
| holds the far wall | all on the Godmother | - | yes | no | 4 | 53 (26%) | 97 (48%) | 53 (26%) | 4 | 1.5 | 2.5 | 2.2 |
| holds the far wall | all on the Godmother | - | yes | yes | 3 | 47 (24%) | 103 (52%) | 47 (24%) | 5 | 0.9 | 2.5 | 2.3 |
| holds the far wall | all on the Godmother | - | yes | yes | 4 | 47 (24%) | 103 (52%) | 47 (24%) | 5 | 1.3 | 2.5 | 2.3 |
| holds the far wall | cut first | 1 a cocoon | no | no | 3 | 129 (64%) | 70 (35%) | 76 (38%) | 4 | 1.9 | 2.1 | 2.8 |
| holds the far wall | cut first | 1 a cocoon | no | no | 4 | 113 (56%) | 82 (41%) | 66 (33%) | 4 | 2.3 | 2.3 | 3.0 |
| holds the far wall | cut first | 1 a cocoon | no | yes | 3 | 136 (68%) | 64 (32%) | 65 (32%) | 5 | 2.0 | 2.0 | 2.4 |
| holds the far wall | cut first | 1 a cocoon | no | yes | 4 | 114 (57%) | 83 (42%) | 59 (30%) | 4 | 2.3 | 2.4 | 2.6 |
| holds the far wall | cut first | 1 a cocoon | yes | no | 3 | 83 (42%) | 117 (58%) | 54 (27%) | 4 | 1.2 | 2.8 | 2.2 |
| holds the far wall | cut first | 1 a cocoon | yes | no | 4 | 83 (42%) | 117 (58%) | 56 (28%) | 4 | 1.7 | 3.0 | 2.0 |
| holds the far wall | cut first | 1 a cocoon | yes | yes | 3 | 92 (46%) | 108 (54%) | 58 (29%) | 4 | 1.4 | 2.7 | 2.1 |
| holds the far wall | cut first | 1 a cocoon | yes | yes | 4 | 76 (38%) | 122 (61%) | 48 (24%) | 4 | 1.5 | 2.9 | 2.0 |
| holds the far wall | cut first | 2 a cocoon | no | no | 4 | 76 (38%) | 91 (46%) | 63 (32%) | 4 | 2.0 | 2.5 | 2.3 |
| holds the far wall | cut first | 2 a cocoon | yes | no | 4 | 52 (26%) | 129 (64%) | 51 (26%) | 4 | 1.3 | 3.1 | 2.0 |

Reading, against the two signals of design §14:

- "All on her saves every sleeper nine times in ten" does not hold: 24% to 34%. She falls before the count in about a third of the fights, at the median in round 4 or 5. Cutting is an answer.
- "Cut first saves every sleeper less than half the time" holds with the round-3 arrival in (38% to 49% at one cut a cocoon, 23% to 26% at two) and does not without it (56% to 71%; 33% to 38% at two cuts). Exit row 12's cell (four sleepers, the arrival in) is 42% to 43%, under its half.
- The reason is the fight, not the count. At one cut a cocoon the cutters are done by the end of round 2, so a won fight saves every sleeper almost every time, and what is left is how often the fight is lost: 18% to 52% under "all on her", 28% to 61% under "cut first", before Nell has a spell. A lost fight closes the pack in that world (decision 0135).
- Surprise changes little. Holding the far wall changes little against "cut first" and costs "all on her" ten to twenty points of lost fights.

Seen on the way, not fixed here: a process that plays fights one after another keeps about 13 MB a finished fight (the sweep was killed at 16 GB after a thousand; it now plays in child processes); `legal_actions` is the slow answer (most of a fight's second); a dead creature still gets a turn start and a turn end in the log.

Still open on this row: the Fanatic and her spells one Concentration at a time (ENG-64 to ENG-66), the climb (ENG-69), `held` and the warning (API-75), then the 200 seeds again and Stas's reading.

2026-12-25 (decision 0157, table #906): Command's turn is a compelled turn, driven by whoever holds the DM's side, not played by the engine. The re-run's harness picks within the word's options, so with Command in the fight it also waits on CON-124 (`tasks/tier-one-in-the-world/`).
