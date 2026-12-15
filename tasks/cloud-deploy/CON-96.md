---
type: Task
id: CON-96
title: "The agent wire: typed wakes, capabilities and settlement"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §2, §4 and §5, contract first (Rule 1, in `nat20-seat-contract`, with fixtures, a CHANGELOG line and the generated Swift): `Hello`/`Welcome` with the device epoch, `Wake` with typed events and context (no model text from the server), `ToolCall`, `ToolResult` with the server's settlement, `TurnDone`/`TurnFailed`, `Cancel`, `Resume`/`SceneReset`; one turn capability per wake held on the server (allowed tools by agent and wake kind, expiry, budget), every call checked against schema, size, budget and the game's preconditions; the old device epoch refused after a takeover; tool calls of one model response sent as one batch and run in order; bounded queues with cancellation and play before diagnostics. It replaces the relay wire (CON-34 to CON-36).

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 3, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-95.
