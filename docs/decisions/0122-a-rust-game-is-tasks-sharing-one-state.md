# 0122. A game on the Rust table is tasks that share one state, not a thread of its own

- **Status:** Proposed
- **Date:** 2026-12-11
- **Decided by:** Stas, in the thread "Finish porting the table to Rust", 2026-12-11 ~07:05Z («Один поток на игру? Нет»), on the CON-54 design (table #681, `docs/design/rust-table-design.md` §7.4), accepted 07:11Z. Claude had proposed one OS thread per game. Refines [0118](0118-the-table-without-node.md)'s "each game's engine session on its own OS thread", which stays for the engine. Accepted on merge.

## Context

The TS loop (`game/src/table/loop.ts`, `state.ts`) runs one piece at a time on Node: a seat tool changes the table's state between two `await`s, and a change and what it tells the seat, the agents and the transcript happen in one synchronous stretch. Decision 0118 put many games in one process as tokio tasks and mpsc ("Actors with Tokio"), with each game's engine on its own OS thread (`nat20_core`'s registry and RNG are thread-local). The CON-54 design had to say how a game's loop, its agent sessions and their tools share the game's state in Rust.

## Options

### A. Each game on its own OS thread, single-threaded inside
`current_thread` runtime and `LocalSet` per game, state in `Rc` and `RefCell`, sessions spawned locally.
- Pro: closest to Node: one piece at a time, the same wake order, so parity is deterministic by construction.
- Con: a thread per game besides the engine's; `!Send` sessions and tools; a second runtime model next to the server's.

### B. Tasks on the server's runtime, state behind a lock
The loop, sessions and tools are ordinary tasks on the shared multi-thread runtime; `GameState` is an `Arc` with a `std::sync::Mutex`, held only between `await`s, never nested.
- Pro: one runtime, `Send` code throughout; games scale over cores; the same code runs on a `current_thread` runtime for the parity harness.
- Con: two of a game's tasks can run at once, so changes made at once land in lock order, not Node's; what a change tells others has to go out under the same lock (design §7.4).

### C. One task owns the state and serves tools from a channel
- Pro: no lock.
- Con: each of some 270 `await`s in the loop becomes a `select!` that also serves tools: a rewrite, not a port, and tools would run in a different order than TS.

## Decision

B. Stas chose one runtime over a thread per game. A game is still an actor from outside (a `GameHandle` with an `mpsc`); inside, its tasks share the state under a lock, and its emits go out under that lock in one order.

## Consequences

Design §7.4 holds the rules: no lock across an `await` (clippy `await_holding_lock`), no nested locks, emits pushed under the lock onto one outbox, a multi-thread ordering test, panic-safe export of the session log, and the parity harness on a `current_thread` runtime. The engine keeps its own OS thread (CON-47). CON-54's PRs follow from it.

## Revisit when

A parity or live run shows an order no lock-order rule explains, or a game's tasks contend on the lock enough to show in turn times.
