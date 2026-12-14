# Agents on the device, tools on the server (4b): system design

- **Status:** Proposed, with decision [0140](../decisions/0140-agents-on-the-device.md). Stas chose 4b in the cloud host discussion (2026-12-14); this page is for his and Astra's review. No rows until he accepts it.
- **Builds on:** decision 0105 (4a: the table composes every model call, the phone carries it), which 0140 would supersede; `docs/scope/cloud-deploy-spec.md`; `docs/design/cloud-deploy-design.md`; decision 0139 (ChatGPT sign-in only).
- **Why now:** OpenAI's Sign in with ChatGPT terms §3.1 say plan requests "must originate from the user's local runtime or a remote runtime only that user controls". Under 4a a server we run composes every request, and the phone only sends it. Under 4b the phone holds the conversation, builds every request and decides every call; the server never sees a ChatGPT token and never writes a model request. When 0105 rejected 4b (2026-11-28), its cost was a second copy of the table's behaviour in Swift. The table is Rust now, so the agent code can be one crate built for both the server and the phone.

## 1. The split

| Stays on the server (deployed on every merge) | Moves to the phone (one Rust crate in the app) |
|---|---|
| The engine (`nat20_core`), every rule, roll and outcome (Rule 4) | Each agent's Responses session: its history, its tool loop, its retries |
| The table loop: who is woken next, and why (`table_loop/`, plain code, not an agent) | Building each request from the prompt pack, the agent's context and its history |
| Every tool, bound to its seat's viewer (`tools.rs`, Rule 3), and the guards (`guards.rs`) | Calling `/v1/responses` with the player's own token (as today) |
| The pack, scenes, the world, the ledger, the human's seat views and lines | Running several agents at once (the AI players' barks in a fight) |
| Agent memory the tools write (`remember`), scene summaries, the transcript, the run record | Nothing persistent beyond one scene's history |
| The prompt pack and the tool definitions, served as data, pinned to the table's build | |

The server stays the referee. The phone is where the agents think. Every effect an agent has on the game goes through a tool on the server, so everything that matters (rules, visibility, guards, records) keeps deploying with every merge.

## 2. One agent turn

```
server loop                          phone (agent runtime)                    OpenAI
  │ Wake{agent:dm, kind:table_turn,      │                                       │
  │      message, tools_rev}  ─────────► │ history += message                    │
  │                                      │ build request (prompt pack, tools) ──►│
  │                                      │ ◄── function_call narrate{...} ───────│
  │ ◄─ ToolCall{agent, call, name, args} │                                       │
  │ run tool (viewer bound, guards)      │                                       │
  │ ─ ToolResult{call, text} ──────────► │ history += result; next request ─────►│
  │                                      │ ◄── done ─────────────────────────────│
  │ ◄─ TurnDone{agent, final_text}       │                                       │
  │ loop decides who is next             │                                       │
```

- **The wake is the seam that exists today.** The loop already wakes an agent with a kind (`DmWake`, `PlayerWake` in `agents/`) and a message, and gets back the final text (a summary, a road card's pick). Under 4b the wake crosses the wire instead of a function call.
- **The phone decides the calls.** How many model calls a turn takes, when to retry, when to give up and report a failed turn are all the runtime's, as `responses/session.rs` decides them now. The server never sees a request body.
- **Tools are bound by the server, not the phone.** Each wake carries a short-lived **turn token** for that agent. A tool call with it runs as that agent's seat only: a player agent's calls see its own view, and only the Narrator's token reaches DM tools. The phone cannot choose a viewer (Rule 3 unchanged).
- **What the server keeps.** Tool calls and their results, everything spoken or narrated (it all goes through tools), `remember` notes, and each final text. That is the transcript and the audit's input, as now.

## 3. Prompts and tool definitions are data

- The prompt files (`prompts/dm.md`, `prompts/player.md`) and the tool definitions (names, descriptions, JSON schemas) are sent to the phone at table open as one **prompt pack**, hashed, and pinned to the table's build. A prompt or tool change ships with the next merge and reaches the next table with no app release, as Stas asked.
- What the runtime fills in (the agent's sheet, the scene's brief for that viewer, the memory) comes from the server at wake time, already projected for that agent's viewer, as `view.rs` writes it today.
- What needs an app release is a change to the runtime itself: how a session runs, how a request is built, how retries work. That code is small and changes rarely, and the wire carries a version so an old app is told plainly to update instead of breaking mid-game.

## 4. The wire

A new **agent wire** replaces the relay wire (Rule 1: contract crate `nat20-seat-contract`, fixtures, CHANGELOG, `xtask gen`, Swift types generated):

- server → phone: `Wake { agent, kind, message, turn_token, pack_rev }`, `ToolResult { call, text, ok }`, `Cancel { agent }` (a turn the table no longer needs);
- phone → server: `Hello { wire, hash, pack_rev }`, `ToolCall { call, turn_token, name, args }`, `TurnDone { agent, final_text }`, `TurnFailed { agent, reason }` (signed out, the plan's limit, a model error past its retries), `CallRecord { … }` (below);
- `GET /table/{id}/pack/{rev}` for the prompt pack.

A locked phone still pauses the game: a wake waits, with no limit, for the phone to come back (0105's rule). A turn in flight when the phone locks is restarted from the wake on return; the history of the scene so far is on the phone.

## 5. Records and replay

- The run record needs the model calls for replay (`--replay-calls`) and for Dina's checks. The phone sends a `CallRecord` (request body and streamed answer) after each call, and the server writes it to the run folder as `responses.jsonl` does today. Nothing in it is a token.
- Replay on the Mac runs the same runtime crate in process with the recorded calls, so the CON-54 harness and the CON-46 replay keep working.
- **All-AI runs on the Mac** run the runtime crate in process with `DirectTransport` (today's dev path). The phone and the Mac run one agent code.

## 6. Moving between devices and losing the phone

- One scene's history lives only on the phone. If the player opens the table on another device mid-scene (R3), the new device starts the scene's sessions afresh from what the server holds: the scene's state, the memory, the summaries of earlier scenes, the transcript of this one. This costs one longer first call, not the game. The same covers an app reinstall.
- A scene's history is never synced to the server. That keeps the conversation on the player's device, which is the point of 4b.

## 7. What this costs and what it changes

- **Latency.** Every tool call becomes a round trip from the phone to the server (about 50 to 150 ms on a mobile network, not measured), on top of today's phone-to-OpenAI hop. A Narrator turn makes several tool calls. To measure: p95 Narrator turn on a phone against today's, gate at scope §6 item 4 (6 s).
- **Server.** Lighter: no histories and no model calls, only the engine, the loop and the tools per game. The host question (one server, or a machine per game on Fly) is unchanged by 4b and decided separately.
- **Phone.** The runtime crate built as an iOS static library (UniFFI or swift-bridge), several concurrent sessions, about 10 k tokens of history per agent per scene in memory.
- **Visibility (Rule 3).** The Narrator's prompts and context (scene secrets, monster numbers) reach the player's device, as they already do under 4a (0105; cloud design §2.10). A player who reads the phone's memory could see them. This is a single-player game; the only one cheated is the reader.
- **Tests.** The runtime crate gets its own tests against a fake server and a fake model. The table's tests drive agents through the same wire with an in-process runtime. Seat goldens are unchanged.

## 8. Rejected

- **Astra's "the phone decides which model calls are necessary" in full** (the phone also runs the loop): the loop is plain code that reads the engine's `awaiting`, and it deploys with the server today. Moving it would put sequencing back into app releases. The phone decides the calls within a turn; the server decides whose turn it is.
- **The whole table on the phone** (cloud option 3): the tools, the engine and the content would leave continuous deployment. Stas: "the tools stay under our control on the server, and we can deploy them freely."
- **Syncing histories to the server** for device moves: it would put the conversation back on our server.
- **A Swift rewrite of the agents:** a second copy of `responses/` and `agents/`, which is what sank 4b in 0105.

## 9. Open questions for Stas

1. **Who wakes whom:** the server loop (recommended, §8) or the phone? Blocking.
2. **A device move mid-scene** restarts the scene's sessions from the server's summaries (recommended, §6), or the histories sync? Blocking.
3. **Call records for runs:** the phone sends a copy of each call to the server for replay and Dina (recommended, §5), or strangers' runs keep only tool calls and narration? Not blocking; ties to the records card (object store vs Git).
4. **Old apps:** the server serves the current and the previous agent wire version and tells older apps to update (recommended)? Not blocking.
5. **The bridge:** UniFFI (Mozilla, MPL-2.0: an unmodified third-party crate is allowed under Rule 7 with a `deny.toml` exception) or swift-bridge (MIT/Apache)? Recommendation: swift-bridge, no licence exception. Not blocking.
