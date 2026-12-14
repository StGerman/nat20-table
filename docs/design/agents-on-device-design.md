# Agents on the device, tools on the server (4b): system design

- **Status:** Accepted by Stas (thread, 2026-12-14 22:26Z: "Now it sounds like a plan"), with decision [0140](../decisions/0140-agents-on-the-device.md); his answer covers §11, question 6 included (rig first). Stas chose 4b in the cloud host discussion (2026-12-14). Revision 2 takes Astra's review of revision 1 (2026-12-14, "keep the split, redesign the distributed execution protocol"): typed wakes, an operation journal, resumable turns, per-wake capabilities, device fencing, server-side settlement, record levels. Rows follow in their own PR.
- **Builds on:** decision 0105 (4a: the table composes every model call, the phone carries it), which 0140 would supersede; decision 0123 and `docs/design/agent-harness-design.md` (agent turns on rig's sans-I/O `AgentRun`); `docs/scope/cloud-deploy-spec.md`; decision 0139 (ChatGPT sign-in only).
- **Why:** OpenAI's Sign in with ChatGPT terms §3.1 say plan requests "must originate from the user's local runtime or a remote runtime only that user controls". Under 4a, a server we run writes every request. Under 4b, the phone holds the conversation, writes every request and decides every call. The server never sees a ChatGPT token and never writes model text. 0105 rejected 4b because it meant a second copy of the agents in Swift. The table is Rust now, so one crate serves the server, the Mac and the phone.

## 1. The split

| Stays on the server (deployed on every merge) | Moves to the phone (one Rust crate in the app) |
|---|---|
| The engine, every rule, roll and outcome (Rule 4) | Each agent's run: its history, its model calls, its retries |
| The table loop: who acts next and why (plain code that reads the engine's `awaiting`) | Turning a typed wake into the model's input, with the prompt pack's templates |
| Every tool, bound per wake to one agent's viewer and allowed tool list (Rule 3); the guards | Calling `/v1/responses` with the player's own token |
| Settlement: when an agent's move counts as made | Local inference policy: budgets, refusing unexpected wakes, stopping in the background |
| The operation journal, memory (`remember`), summaries, transcript, run record | One scene's history and the checkpoint of the run in progress |
| The prompt pack and tool definitions, served as versioned data | |

The server is the referee and the phone is where the agents think. Every effect an agent has on the game goes through a tool on the server, so rules, visibility, guards and records keep deploying with every merge.

## 2. Typed wakes: the server sends events, the phone writes the words

Today the loop writes model text: `table_loop/fight.rs` builds "Narrate these events for the table in one to three sentences.", and `responses/session.rs` puts the briefing into the history as a user message. Under 4b that text would be the server composing part of every request, which is the weak point Astra found for §3.1.

- A wake carries **no model text**: `Wake { wake_id, agent, kind, revision, events: [seq…], context, deadline }`. `kind` is the existing `DmWake` or `PlayerWake`. `events` are engine event numbers the phone already has. `context` is typed data (phase, whose turn, the card's choices, the words the Narrator already used in this fight).
- The phone's runtime renders the briefing from the prompt pack's templates (the same sentences that live in Rust today move into the pack as data) and decides whether a model call is needed at all.
- What reaches the phone as data, already projected for that agent's viewer: its sheet, the scene brief, memory and summaries. A later scene's secrets stay on the server until that scene loads.

## 3. One agent turn, and what happens when it breaks

```
server                                     phone (runtime: rig AgentRun per agent)          OpenAI
  Wake{w47, dm, narrate, rev 17, events} ─►  render briefing, checkpoint(w47, step 0)
                                             CallModel ──────────────────────────────────────►
                                             ◄──────────────── function_call pass_time{30m}
  ◄─ ToolCall{w47, op 1, rev 17, args}       checkpoint(w47, step 1: op 1 sent)
  journal: (w47, op 1, digest) → run once
  ─ ToolResult{w47, op 1, rev 18, outcome, settles} ─►  checkpoint(w47, step 1: op 1 = result)
  ...                                        CallModel … Done
  ◄─ TurnDone{w47, final}                    drop checkpoint
```

- **Operation journal (server).** Every tool call is keyed by `(table, wake_id, op_id)` and stores its argument digest, status (`running`, `done`), result and the revision it produced. The same key with the same digest returns the stored result without running again. The same key with other arguments is refused. A call that is still running is awaited, not run twice. This adds a deduplication layer beside today's `one_at_a_time` in `state.rs`, which serialises changes but does not deduplicate them.
- **Resume, never regenerate.** The runtime keeps a checkpoint of each run: rig's `AgentRun` is a serialisable sans-I/O state machine (`agent-harness-design.md`), so the checkpoint is that state plus the accepted calls and results. After a lost connection or a killed app, the phone sends `Resume { wake_id, ops_sent }`. The server answers with every committed result, and the run continues from its checkpoint. A model call interrupted before any tool call is simply made again. A run interrupted after a tool call is never started over, because a fresh model call could make a different call with a new id for the same intended effect.
- **Phone lost or replaced.** If no checkpoint exists (a new device, a reinstall), the server ends the open wake as interrupted, keeping its committed effects, and wakes the agent again with a `SceneReset`: the scene's sessions restart from the server's projected summaries, transcript and committed operations. Raw history is never synced.
- **Two devices.** Opening the table on a second device is an explicit takeover: the server raises the `device_epoch` and refuses every message carrying the old one, including late results and calls after a cancel.
- **The idle limit wins.** Thirty minutes with no phone ends the table whatever wake is open (R6).
- **First milestone, no model:** a scripted Narrator commits a tool, the connection drops right after, the turn resumes on another device, and the world shows exactly one change. This test gates everything else.

## 4. Capabilities: the player is also the Dungeon Master

A modified app can read the Narrator's context, write its own narration and call any tool the phone is allowed to call. Cheating at a single-player game is acceptable. Corrupting our evaluation records or exhausting the server is not.

- Each wake gets an opaque **turn capability**, held server-side as `{table, account, device_epoch, wake_id, agent, kind, allowed_tools, expiry, budget}`. A summary wake has no world-changing tool. A player's wake reaches only its own character's tools. Only a Narrator wake of a kind that needs it can `pass_time`, place creatures or end a scene.
- The server checks every call against its schema, payload size, budget and the game's preconditions. Nothing relies on the phone behaving.
- Records from the phone are untrusted evidence (§6).

## 5. The wire

The agent wire replaces the relay wire (Rule 1: `nat20-seat-contract`, fixtures, CHANGELOG, `xtask gen`, generated Swift).

| Message | Carries |
|---|---|
| `Hello` → `Welcome` | wire version, runtime capabilities, pack versions it supports, device epoch, resume cursor |
| `Wake` | wake id, agent, kind, revision, events, typed context, deadline |
| `ToolCall` | wake id, op id, expected revision, name, args |
| `ToolResult` | op id, committed revision, typed outcome, **settlement** (e.g. a combined player decision settles as `end_turn`, today's `settles_as`) |
| `TurnDone` / `TurnFailed` | wake id, typed final output / structured failure and whether it can be retried |
| `Cancel` → acknowledgement | wake id, reason |
| `Resume` / `SceneReset` | open operations and committed results / per-agent reset with its projected seed |
| `GET /table/{id}/pack/{version}` | the prompt pack |

- **Settlement belongs to the server.** It decides from accepted effects when an agent's move counts as made, as `dm.rs` and `player.rs` do now (early settle, a late `remember` still valid after settlement, 0053). `TurnDone` only means the runtime has finished draining.
- **Tool calls the model makes together are sent as one batch** and run in order on the server. Today they are requested in parallel but run one by one (`responses/session.rs`).
- Queues are bounded. Cancellation and play go before diagnostics. A record upload never blocks a turn.

## 6. Prompt packs and versions

- A pack holds the prompt files, the briefing templates (§2), the tool definitions and the settlement rules each tool reports. It is versioned on four separate axes: template language, variables, tool schemas and result types. A hash shows integrity, not compatibility.
- `Hello` lists the versions the app's runtime can run. A table opens only on a pack the app supports; otherwise the app says plainly that it needs an update, before the game starts, never in the middle of one. Prompt and tool changes inside a supported version ship with the next merge, as Stas asked.
- `dm.rs` builds much of the Narrator's prompt in Rust today (and adds tools by the adventure's capabilities). That code moves into the pack as templates plus typed variables. This is part of the work, not a free move.
- The server keeps serving every game on the pack version it started with, for the game's life (R3).

## 7. Records

| Level | What | Who |
|---|---|---|
| Authoritative | engine commands and outcomes, accepted tool calls and results, the guarded transcript | every game, server-side |
| Diagnostics | timings, model, pack version, token counts, failure codes | every game, minimal |
| Full replay | each model request and response | Stas's and developers' games; a stranger only by opt-in |

- Each Responses request carries the whole history, so uploading every request would copy the scene's conversation to the server, which is what 4b keeps off it. Full replay is therefore opt-in.
- Dina checks narration against the engine's record. That is the authoritative level: she needs the engine log and the transcript, not the model calls.
- `--replay-calls` (exact model replay) stays a developer tool on full-replay games. It matches request bodies (`responses/record.rs`), so a full-replay record also logs every `Resume` and `SceneReset` with its projected seed, at its place in the run, and replay applies them at the same points; otherwise a game with a device move cannot be replayed.

## 8. Latency: expect to miss 6 s at first

- Our own Mac measurements already show Terra per-call p95 of 4.0 to 9.9 s across prompt variants (0112). Add a wake hop and 150 to 400 ms per sequential tool round trip on a mobile network (Astra's estimate, not measured).
- Measure three numbers separately on a phone: time to first visible text, committed narration (settled), full completion. The scope's 6 s gate is on narration. 0053's settle can come before completion.
- In order: drop model calls that aren't needed; send what the agent will read with the wake (sheet, options) so it needs fewer tools; batch one response's tool calls; then consider showing provisional narration locally after the visibility check.

## 9. Order of work

1. **Rig first (0123, R2), on the server, as planned.** Then split out the runtime crate. Replacing the agent harness and moving it to another device in one step is two risks at once. `AgentRun` is also what makes the checkpoint in §3 cheap.
2. **The resume test of §3 with a scripted Narrator and no model.** It gates the rest.
3. Typed wakes and the pack (§2, §6). The agent wire under Rule 1. Capabilities and the journal.
4. The iOS build of the runtime: swift-bridge, after a spike on cancellation, concurrent agents and memory ownership; UniFFI as a fallback.
5. Phone latency measured against §8.

## 10. Rejected

- **The phone runs the loop as well** (Astra's first proposal): sequencing would ship only with app releases. The server picks the next actor; the phone owns inference.
- **The whole table on the phone:** the tools, engine and content would leave continuous deployment.
- **Syncing histories to the server** for a device move: the conversation would sit on our server.
- **Restarting an interrupted turn from its wake** (revision 1): it can apply an irreversible effect twice.

## 11. Questions for Stas

Astra answered revision 1's five questions. Her answers, now in the design, are my recommendations too:

1. The server picks the next actor; the phone owns inference. In §1.
2. A device move rebuilds sessions from projected summaries, transcript and committed operations, with no history sync. In §3.
3. Full model-call records are opt-in; authoritative records for every game. In §7, and it shrinks the records card's question: strangers' Git-bound records hold no model calls.
4. Current and previous wire versions plus capability negotiation; a game keeps its pack for its life. In §6.
5. swift-bridge after an iOS spike, UniFFI as a fallback. In §9.

Decided:

6. **Rig before the split** (§9.1): yes (Stas, 2026-12-14, with his acceptance of revision 2).
