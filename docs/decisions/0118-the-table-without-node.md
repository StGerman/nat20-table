# 0118. The table without Node: compiled now, or rewritten in Rust

- **Status:** Proposed
- **Date:** 2026-12-06
- **Decided by:** Stas. He asked in the project chat, 2026-12-06 22:30Z: «как бы ты построил систему где для nat20-table не требуется npm и js?», and picked the goal "one language, Rust" (option B) on a card in the thread "Design moving the table to Rust", 2026-12-06 23:19Z, and "now, with the freeze" on the next card at 23:21Z. Claude had recommended A, for an install with no Node. Accepted on merge.

## Context

The table (loop, Narrator and player agents, seat tools, the Responses session, the seat and relay wires, packs, the dev harness) is 25,793 lines of TypeScript on Node, with 13,074 lines of tests; the engine is Rust behind a JSON-lines stdio contract. Under 0105 the table composes every model call and the phone carries it. The compiled table (`bun build --compile`, 92 MB) already started from a signed Mac app with no shell `PATH` (CON-20). Core does not build for wasm, so the engine stays native in every option. Facts and counts: `docs/design/rust-table-design.md` §2.

## Options

### A. The current table compiled to one file, inside a Mac app
- Pro: an install with no Node and no Terminal in 2 PRs, about 1 hour of Stas's review, no freeze, nothing rewritten.
- Con: tests run on Node, the app ships on Bun; one more build to keep green. Does nothing for one language or the phone. Signing needs the Apple Developer account.

### B. The table rewritten in Rust as one binary, the engine called in process
- Pro: no npm, no TS codegen, one toolchain; the seat wire becomes contract-first and the app's Swift wire types generated; the first half of a table on the phone (0105 option 2).
- Con: about 45,000 lines, 25 to 27 PRs, about 23 hours of Stas's review, 7 to 9 weeks, `table/` and `agents/` frozen for 4 to 5 weeks, which holds back every content milestone by the same; more 0.x crates under Rule 9.

### C. Nothing now
- Pro: free.
- Con: Node stays; A is still owed when the first outside player comes.

## Decision

B. The goal is one language and less glue (design §3 goal b), not only an install with no Node, and A does nothing for that. It starts now, with the freeze of design §8 (Stas, card, 2026-12-06 23:21Z): `seat-wire/` and `relay-wire/` from B3, `pack/` from B6, `table/` and `agents/` from B7, each until the cutover; Claude had recommended B0 to B3 now and the loop after the content milestones.

## Consequences

Design §7 order (seat wire and Responses session first, loop last), the semantic oracle of §7.2, the freeze of §8; this record supersedes 0105's "the table stays on Node" (not its variant) and the CLAUDE.md Commands, Layout and Architecture sections change at cutover. Many games in one process (design §5.3), Stas, 2026-12-06 23:31Z: plain `tokio` tasks and `mpsc` channels on the "Actors with Tokio" pattern, one `axum` server routing by table id, each game's engine session on its own OS thread; no actor framework. Proposed 2026-12-11, for Stas's OK (design §7.4): each game's loop, agent sessions and tools are tasks on the server's runtime that share the game's state behind a lock held only between `await`s, still an actor from outside (Stas, 2026-12-11: no thread of its own per game). Tables are started, listed, shown as a QR code and stopped from the terminal by the binary `nat20` (`serve|new|ls|qr|stop`), its own crate `crates/nat20-cli` (design §5.4; Stas, 2026-12-06 23:33Z to 23:35Z). In every option, the process that builds the `fineprint://` link prints its QR code (design §6).

## Revisit when

The first outside player needs an install (A); OpenAI rules out calls a server composes on a player's token (B toward the phone); or the content milestones close and `game/` churn falls well below its current 620 lines a day (B becomes cheaper).

## Sources

`docs/design/rust-table-design.md`; Yan's tender (cloud fallback) in the thread "Design moving the table to Rust", 2026-12-06; decisions 0091, 0105, 0111, 0113; CON-20, CON-21, CON-41.
