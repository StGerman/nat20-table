---
type: Task
id: CON-47
title: "B1: the table calls the engine in its own process"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

`nat20-api-server` is already a library (`src/lib.rs`, `Server::handle_line`) with a 31-line stdio main. Done: a typed `Session::handle(Request) -> Response` on the contract's types, each game's session on its own OS thread behind a request channel (core's dice generator is `thread_local!`, design §5.3), so two games in one process never share a generator or a seed, a panic caught at that boundary and answered as an engine error, a test that drives a fixture through it; the stdio binary and the conformance fixtures stay as they are. Rule 5 unchanged: only `adapter/` uses `nat20_core`.

## Status

done 2026-12-07: `nat20_api_server::Engine` (`src/engine.rs`) owns a `Server` on a thread named `nat20-engine-<name>`, takes typed `Request`s on a channel and answers on a one-shot reply; `Server::handle(Request) -> Response` is the typed call, `handle_line` now wraps it; a caught panic answers `internal` and that engine answers so from then on; `tests/engine_thread.rs` drives `duel.jsonl` through it, twice at once on two threads. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B1), decision 0118. Price: about 300 lines, 0.5 thread-day, 0.2 h review.
