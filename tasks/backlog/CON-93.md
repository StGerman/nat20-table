---
type: Task
id: CON-93
title: "A serverless table: the game rebuilt from its log on every step, with saves"
pri: P2
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

After v1.0 (Stas, 2026-12-14, in the cloud host design discussion). Today a table is a process that holds its game in memory for two hours: the engine's `Session` (core's world, the log, the prompt, the roll counter, the ledger, core's thread-local dice), the agents' histories and the loop mid-turn. The goal is a table that pays per request (Lambda, API Gateway WebSocket, a store) and survives a deploy, a crash or a night:

- the engine is rebuilt per step by replaying its request log (`engine-log.jsonl`) on a fresh server from the recorded seed, as Dina's digest already does (`crates/nat20-devkit/src/digest.rs`); the session log alone cannot rebuild state. How long a replay takes late in a game is not measured;
- the loop becomes a state machine saved after every step (a model call out through the phone, a vote, a timer), which rewrites what CON-53 ported;
- the agents' histories are stored as the exact Responses `input` arrays (prompt caching depends on the prefix), in a blob store; AWS AgentCore Memory was named and is more than this needs;
- each game stays pinned to the build it started on (a Lambda version), so a deploy never changes a game in play.

This is also the saves of the product spec's P2 (`docs/scope/cloud-deploy-spec.md` §6). Needs a design and Stas's yes before any code.

## Status

todo. Written 2026-12-14 at Stas's ask («запиши в backlog на post-v1»). Its saves went into v1 on 2026-12-29 with a design of their own (`docs/design/saves-design.md`, CON-146 to CON-151); what stays here is the serverless table.
