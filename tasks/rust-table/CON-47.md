---
type: Task
id: CON-47
title: "B1: the table calls the engine in its own process"
pri: P1
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

`nat20-api-server` is already a library (`src/lib.rs`, `Server::handle_line`) with a 31-line stdio main. Done: a typed `Session::handle(Request) -> Response` on the contract's types, a panic caught at that boundary and answered as an engine error, a test that drives a fixture through it; the stdio binary and the conformance fixtures stay as they are. Rule 5 unchanged: only `adapter/` uses `nat20_core`.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B1), decision 0118. Price: about 300 lines, 0.5 thread-day, 0.2 h review.
