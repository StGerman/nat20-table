---
type: Task
id: CON-94
title: "The Narrator and players on rig's AgentRun (agent harness step R2)"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Step R2 of `docs/design/agent-harness-design.md` §5 (decision 0123): the Narrator and the players run on rig's `AgentRun`, and the old `session.rs` loop, `body.rs` and `stream.rs` go, with no dual path left; scripted and replay tests pass; a full all-AI Mill run passes with AI turn p95 at 10 s or less and narration p95 at 6 s or less.

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 1 and decision 0140 (accepted by Stas, 2026-12-14). Stas answered its question 6 yes: rig on the server first, before the runtime is split out for the phone, so the two risks come one at a time. Builds on AGT-181 (step R1).
