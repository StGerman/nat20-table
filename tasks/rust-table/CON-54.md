---
type: Task
id: CON-54
title: "B8: the loop and the agents in Rust, and the parity harness"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: the loop as one actor per game that owns its state and takes messages on a channel (design §5.3, inside as §7.4), `loop.ts`'s behaviour, the scripted seat, the Narrator, the players, describe and suggest in Rust; a parity harness runs both tables on the scripted fixtures, the seat tapes and CON-46's recordings and compares by design §7.2 (exit rows 1 and 2), in CI; and `nat20 new <adventure> [--lang] [--seat phone|ai]` starts a real game on the running server and prints its link and QR code (design §5.4).

## Status

partial. Design accepted in `docs/design/rust-table-design.md` §7.4 (Stas, 2026-12-11): each game a task on the server's runtime, its state behind a lock; the harness in three layers; 5 PRs. Price: about 12,600 lines, 6 PRs, 13 to 18 thread-days, 6.5 h review (Yan's, from 2026-12-06).

In Rust now: `nat20_table::table_loop` plays a game on the engine's test scenes with scripted agents (fights, reactions, barks, the human's turn and options, explore rounds and talk rounds, the scene passes, the run's end and its report), `nat20_table::agents` the traits the loop wakes, `nat20_table::scripted` the scripted players, the yard and trail Narrators and the scripted seat. `cargo run -p xtask -- table <setup.json> <run-dir>` plays one game; `game/test/loop-parity.test.ts` plays 11 games on both loops (the yard with three AI players and the Milestone 3 trail, several seeds, both combat policies, the situation panel on and off, `m5_yard` and `m3_trail` among them) and compares the transcript, the seat inputs and the session log byte for byte.

Left: the talk, bark, hand and surrender policies of the scripted players and the `m7` fixtures; the road, cards, level-up and campaigns (the loop refuses them for now); the model agents with their tool names, descriptions and schemas; `nat20 new <adventure>` and the CON-46 recording replayed on the Rust table.

2026-12-07 (CON-46): a recording answers a call by its body (sha256 of the body with object keys sorted), so a recording made before an edit of a prompt, a scene or a tool's description stops at the first call that edit changes. The harness records the fixtures it replays on the code it compares (one scene is about 3 min of model time and 18 MB raw; with the request bodies dropped for their keys and the `instructions` and `tools` the answers echo dropped, about 170 KB gzipped) and says how an edit refreshes them, or matches calls in a way that survives such an edit. CON-46's full baseline (nat20-runs `runs/full-2026-12-06T23-39-11-351Z`) replays on today's code only.
