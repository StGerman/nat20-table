---
type: Task
id: CON-94
title: "The Narrator and players on rig's AgentRun (agent harness step R2)"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: Step R2 of `docs/design/agent-harness-design.md` §5 (decision 0123): the Narrator and the players run on rig's `AgentRun`, and the old `session.rs` loop, `body.rs` and `stream.rs` go, with no dual path left; scripted and replay tests pass; a full all-AI Mill run passes with AI turn p95 at 10 s or less and narration p95 at 6 s or less.

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 1 and decision 0140 (accepted by Stas, 2026-12-14). Stas answered its question 6 yes: rig on the server first, before the runtime is split out for the phone, so the two risks come one at a time. Builds on AGT-181 (step R1).

2026-12-20: code done, run owed (table PR "Agent turns on rig's AgentRun"). Every agent turn (Narrator, players, the clerk) is one `rig_agent::run::AgentRun` that the session task steps; rig-core's Responses wire in the ChatGPT dialect writes each body and reads each reply, behind our `Transport` (relay, direct, fake, record, replay) unchanged. `stream.rs`, the loop in `session.rs` and the body half of `body.rs` are gone; what stays ours is the driver (settle, stop, cut with `NOT_RUN`, the clock held while the phone is away, retries) and the wire's config (the table's instructions word for word, no stored ids in the history). rig is pinned `=0.47.2`, default features off (no HTTP client, no runtime). Bodies change shape once (N01, N02 dropped by the design): user messages go as `input_text` parts and the reasoning asks for an `auto` summary. A new test records a turn through the rig path and replays it with no model. Left for done: the full all-AI Mill run with AI turn p95 at 10 s or less and narration p95 at 6 s or less, on Stas's Mac.
