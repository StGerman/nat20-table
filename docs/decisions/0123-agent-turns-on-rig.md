# 0123. After the cutover, agent turns run on rig's sans-I/O run, driven by our session task

- **Status:** Proposed
- **Date:** 2026-12-11
- **Decided by:** Stas, card in the thread "Mark code to delete after CON-56" (2026-12-11 14:41Z): A, rig. He had asked for the comparison of rig-core and AutoAgents and a final design (14:31Z). Accepted on merge.

## Context

Once the TypeScript table is gone (CON-55, CON-56), two requirements that kept our own Responses loop byte-equal to TS are dropped (N01 old recordings replay, N02 byte-equal output; Stas, 2026-12-11). The table still needs: the phone carries every call (relay, 0105), sorted JSON keys, plain tokio tasks sharing one state (0122), tests without a model, early settle, cut with `NOT_RUN`, and a turn clock that stops while the phone is away. Stas also moved the deterministic agent rules (F33, F34, F36) into prompts and wants the optional model features (F29, F30, F31, F35) as side agents. Our session, wire and tracing code is 2,108 lines. Design: `docs/design/agent-harness-design.md`.

## Options

### A. rig (`rig-core` + `rig-agent`): our driver steps `AgentRun`, our relay is its `Transport`
- Pro: the turn loop's decisions sit in a sans-I/O state machine we step ourselves, so settle, cut and hold stay ours; the wire and the transport are separate, so the relay plugs in as is; Responses and the ChatGPT dialect are built in; keys sort by name; cuts about 1,300 lines.
- Con: a breaking 0.x minor every 2 to 3 weeks; "sans-I/O" is the crate's claim until our pilot tests it.

### B. AutoAgents (`autoagents-core` + `autoagents-llm`)
- Pro: actors, topics and supervision for agents that talk to each other; derive macros for tools.
- Con: its executor owns the loop, so settle, cut and hold become hook aborts; its OpenAI backend owns its HTTP client, so the relay needs our own provider and our body and stream code stay; `ractor` and `tokio/full` always compiled; no release since 2026-07-08; cuts about 200 lines.

### C. Keep our own loop
- Pro: no dependency, no churn, already ported and tested.
- Con: 2,108 lines of wire, loop and tracing code that a maintained crate now covers; side agents and typed tools are ours to build.

## Decision

A, after CON-55: first behind our transport with one side agent (F29 suggestions), then the Narrator and players at CON-56, then tracing. It beats B because the table must keep the turn clock, and only rig hands the loop's decisions back to the caller. It beats C on lines once byte parity with TS is no longer required.

## Consequences

- New deps `rig-core` and `rig-agent`, pinned `=0.47.x`, one bump PR a month; a CI check that no crate turns on `serde_json/preserve_order`.
- `responses/session.rs` shrinks to the driver; `body.rs` and `stream.rs` go at CON-56; `tracing.rs` goes after.
- Side agents are off by default and switched on per table, because they spend the human's ChatGPT plan.
- No task rows until Stas accepts the design.

## Revisit when

rig breaks `AgentRun` or `Transport<W>` twice in a quarter or stops releasing for 6 months; agents must talk to each other outside the table loop (then B); the loop moves to the phone (4b).

## Sources

`docs/design/agent-harness-design.md` §2 (facts read from both crates' sources on 2026-12-11); the deletion audit "Code to delete after CON-56" (project files).
