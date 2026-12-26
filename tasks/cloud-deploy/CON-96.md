---
type: Task
id: CON-96
title: "The agent wire: typed wakes, capabilities and settlement"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §2, §4 and §5, contract first (Rule 1, in `nat20-seat-contract`, with fixtures, a CHANGELOG line and the generated Swift): `Hello`/`Welcome` with the device epoch, `Wake` with typed events and context (no model text from the server), `ToolCall`, `ToolResult` with the server's settlement, `TurnDone`/`TurnFailed`, `Cancel`, `Resume`/`SceneReset`; one turn capability per wake held on the server (allowed tools by agent and wake kind, expiry, budget), every call checked against schema, size, budget and the game's preconditions; the old device epoch refused after a takeover; tool calls of one model response sent as one batch and run in order; bounded queues with cancellation and play before diagnostics. It replaces the relay wire (CON-34 to CON-36).

## Status

partial, 2026-12-26: a wake carries its typed `context` (CON-97's templates write it), and `drive` is a wake kind. 2026-12-20: the wire's messages are in `nat20-seat-contract::agent` (fixture `contract/seat/agent/turn.jsonl`, protocol §10) and the referee answers them (`crates/nat20-table/src/referee.rs`): wakes with their capability (tools, budget, deadline) held on the table, every call checked against it and its arguments, run once through CON-95's journal, one model response's calls run in order and answered together, settlement on each result, epochs fencing a device that was taken over, `resume` and `scene_reset` on `hello`, `cancel`. Left: the route that carries the wire, the table loop waking agents through it in place of the relay, the tool schemas checked per tool, bounded queues with play before diagnostics, and the old relay's retirement.

Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 3, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-95.
