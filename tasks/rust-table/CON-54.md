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

In Rust now: `nat20_table::table_loop` plays a game with scripted agents (fights, reactions, barks, the human's turn and options, explore and talk rounds, the scene passes, the run's end and its report), `nat20_table::agents` the traits the loop wakes, `nat20_table::scripted` the scripted players (both combat policies, hands, declarations, barks, a vote for the own move), the yard, trail, walk-on, chain, road, card-words, road-proposing and rout Narrators and the scripted seat (fight, caravan, leveller, lines typed at cards). The living world is in the loop too: the campaign's start and day limit, road cards for the human and the AI players, own moves and their falls, held scenes, nights, the escort's pay, the journey's end, the DM's road steps, level-ups, and the DM's suggested cards. `cargo run -p xtask -- table <setup.json> <run-dir>` plays one game; `game/test/loop-parity.test.ts` plays 38 games on both loops (the yard, the Milestone 3 trail, the party walked with and without talk, the Silent Mill from Scene 1 to 6 with and without a human, the test pack's road, Fair in Wend's whole contract with and without a human and with own moves that hold or fall, and a level-up; `m5_yard`, `m3_trail`, `m7_adventure` and `m7_adventure_ai` among them) and compares the transcript, the seat inputs and the session log byte for byte, every briefing, and the report. Barks race the loop on the runtime (§7.4), so their games are checked on Rust alone.

The model agents are in Rust too: `nat20_table::agents::player::ModelPlayer` and `agents::dm::ModelDm` on CON-50's sessions, with their system prompts, every tool's name, description and input schema (`agents::schema`, written as zod writes it, arguments refused in zod's words), and the declaration a hand answer becomes. They write English only: the Russian prompt sections (F08) and the narration preview (F31) are not ported, as Stas dropped them (2026-12-11). Their tests run every pack's prompts and tool lists and a Narrator's and a player's wake on a scripted model against the real engine; they are not compared with TS, since byte parity is no longer a requirement (Stas, 2026-12-11).

A live game runs on the Rust table: `nat20 new <adventure> [--seat phone|ai]` (`TableSource::Adventure`, fixture `contract/seat/adventure.jsonl`) has the running server cast the pack, start its engine, the model Narrator and players, and play it to its end in `nat20_table::live` with `play:full`'s limits (120 minutes, 12 quiet rounds). The phone at the human's seat makes the model calls through the relay; with `--seat ai` nobody sits there and the server calls with the ChatGPT sign-in in its `NAT20_CHATGPT_TOKEN_FILE`. The engine session opens at the pack's site, so deeds hold across scenes. The run folder is `runs/<adventure>-<time>/` (`transcript.jsonl`, `inputs.jsonl`, `session-log.jsonl`, `report.json`, and `seat-wire.jsonl` when a phone sits at the table), written on a stop and when the server stops too. A living-world pack (Fair in Wend) plays its campaign: it starts at the start place with the whole party in the caravan, and the Narrator and the AI players get the road tools; a saved party (roster) is not loaded or saved. The game plays in English (F08 dropped). Not in the Rust run: `run.json`, `usage.jsonl`, Langfuse tracing and the audit.

A live all-AI Mill played on the Rust table on Stas's Mac on 2026-12-11 (build d2262b6): Scenes 1 to 6 in 18.8 minutes, 1 retry, no fallback (run `the_silent_mill-2026-12-11T15-33-43-727Z`); an earlier run on the same build lost the party in Scene 5. Neither was checked by Dina or the roll audit, which the Rust run does not write yet.

Left: the seat's pictures, chapter pages and map (the suggester and the describer come back after CON-55 as side agents, decision 0123, so they are not ported).

2026-12-07 (CON-46): a recording answers a call by its body (sha256 of the body with object keys sorted), so a recording made before an edit of a prompt, a scene or a tool's description stops at the first call that edit changes. The harness records the fixtures it replays on the code it compares (one scene is about 3 min of model time and 18 MB raw; with the request bodies dropped for their keys and the `instructions` and `tools` the answers echo dropped, about 170 KB gzipped) and says how an edit refreshes them, or matches calls in a way that survives such an edit. CON-46's full baseline (nat20-runs `runs/full-2026-12-06T23-39-11-351Z`) replays on today's code only.
