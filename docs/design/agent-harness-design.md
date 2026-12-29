# Agent harness after the cutover: rig, not our own loop

- **Status:** Proposed; Stas picked rig on a card (2026-12-11 14:41Z), accepted on merge (decision [0123](../decisions/0123-agent-turns-on-rig.md))
- **Date:** 2026-12-11
- **Asked by:** Stas, in the thread "Mark code to delete after CON-56" (2026-12-11 14:31Z): compare rig-core and AutoAgents and finalise the design. Earlier the same day he moved the table's deterministic agent rules and the optional model features out of table code, "into the agent, or a standalone agent harness".
- **Scope:** how the Rust table runs model agents once the TypeScript table is gone (after CON-55, finished by CON-56). No code and no task rows until Stas accepts it.

## 1. What the harness must do

### Functional
| # | Requirement | Today (Rust stack, table #687) |
|---|---|---|
| H1 | Run one agent's turn: send the history, run the tools it asks for, call again until it stops | `responses/session.rs` (765 lines) |
| H2 | The Narrator and 2 to 3 AI players, each its own history, one turn at a time per agent | `SessionHandle`, one task per agent |
| H3 | Settle a turn early: a settling tool's success answers the caller while the run drains on (`settle_on`, so a later `remember` is still kept); a stopping tool ends further model calls once that response's calls ran (`stop_on`) | session |
| H4 | Cut a turn: the table stops it, unrun calls get the `NOT_RUN` answer, history stays valid | session |
| H5 | Hold the turn clock while the phone that carries the call is away | `Transport::held` |
| H6 | Side agents: one-shot model calls beside the turns: suggestions (F29), the person card in the hero's words (F30), a streamed narration preview (F31; built from the Narrator's own call instead, decision 0161), background reactions in fights (F35) | not ported; TS only |
| H7 | Rules that were table code become prompt text: the fight variety hint (F33), the talk floor (F34), numbered choices (F36) | TS and Rust code |

### Non-functional (as Stas left them on 2026-12-11)
| Kept | Means here |
|---|---|
| N05 visibility | a player agent's tools bind its own viewer; a side agent reads only a seat-visible view |
| N06 the engine rolls | tools never set a result; the harness only routes calls |
| N08 sorted keys | every request body sorted by key; no `serde_json/preserve_order` in the tree |
| N09 the relay | the phone carries every model call; no token on the table |
| N10 / 0122 | plain tokio tasks on the shared runtime; game state behind a mutex never held across `await` |
| N12 observability | a Langfuse trace a turn, usage recorded |
| N13 testable without a model | scripted agents, recorded calls replayed |
| N14 (narrowed) | AI turn p95 ≤ 10 s, Narrator narration p95 ≤ 6 s |
| N15 reliability | retries, relay hold, idempotent engine requests |

| Dropped | What it frees |
|---|---|
| N01 old recordings replay | the CON-46 baseline and the JS-order request key may stop replaying |
| N02 byte-equal to TS | request bodies may change shape; the TS parity tests retire at CON-55 |

## 2. Candidates

Facts read from the crates' sources on 2026-12-11.

| | **rig** (`rig-core` + `rig-agent` 0.47.2) | **AutoAgents** (`autoagents-core` + `-llm` 0.4.0) | **Our own** |
|---|---|---|---|
| Licence | MIT | MIT OR Apache-2.0 | ours |
| Last release, cadence | 2026-12-02; a breaking 0.x minor every 2 to 3 weeks (0.39 in June to 0.47 in November) | 2026-07-08; nothing since | n/a |
| Downloads | rig-core 5.37 M, rig-agent 1.11 M | about 26 k | n/a |
| Our relay underneath | yes: `driver::Transport<W>` takes the encoded request and returns the reply's frames; the wire (Responses) and the transport are separate | no plug point: the OpenAI backend owns its `reqwest::Client`; a relay means our own `ChatProvider`, so our body and stream code stay | `Transport` (relay, direct, fake, record, replay) |
| Responses API | yes, including encrypted reasoning items, plus a `chatgpt` dialect for the subscription backend | yes, in the OpenAI backend | yes |
| Who owns the turn loop | we do: `rig_agent::run::AgentRun` is a sans-I/O, serialisable state machine (`CallModel`, `CallTools`, `Done`); our driver decides when to call, when to stop and what to answer | the executor's `TurnEngine`; hooks may veto a tool call; `max_turns` | we do |
| H3 settle, H4 cut, H5 hold | in our driver: stop stepping, `answer_all` with `NOT_RUN`, pause while held | only by aborting from hooks; no stepper to pause | yes |
| Tools | typed tools with schemars schemas (`rig-derive`), optional | `#[derive(Tool)]` with schemars | hand-written schemas |
| Record and replay | `serve::Recorder` + `rig-cassette`; ours can stay under the transport | none built in | transport-level, keyed by sorted body |
| Telemetry | OpenTelemetry GenAI semantic conventions | `log` and its own events | OTLP JSON to Langfuse (426 lines) |
| Sorted keys | no longer forces `preserve_order`; keys sort by name | no `preserve_order` in its own manifests | sorted |
| Weight it brings | small core; HTTP engine optional; `rig-agent` with default features off carries no async runtime | `ractor` and `tokio/full` always on native; `reqwest` and `ureq`; a 4-trait `LLMProvider` (chat, completion, embedding, models) for any provider; about 51.7 k lines in 3 crates | none |
| Multi-agent orchestration | none built in | yes: actors, topics, supervision | the table loop (floor, barks, turns) |

AutoAgents' strength is orchestration between agents. The table already orchestrates, and that is table semantics, not harness: who speaks, when a fight turn ends, who hears a bark. What the table needs from a harness is a single-agent turn engine that lets it keep the clock. rig gives exactly that piece and leaves the rest to us; AutoAgents takes the loop and leaves us the wire.

### What each would cut (code lines without tests, estimates)

| Our file | Lines | With rig | With AutoAgents |
|---|---|---|---|
| `responses/session.rs` | 765 | about −500 (a driver of about 250 stays) | about −400 |
| `responses/body.rs` | 197 | about −150 (wire config stays) | 0 |
| `responses/stream.rs` | 165 | −165 | 0 |
| `responses/direct.rs` | 419 | about −250 (the `x-codex` window reading stays) | 0 |
| `usage.rs` | 136 | about −80 | 0 |
| `tracing.rs` | 426 | about −300 (an OTLP exporter crate carries it) | 0 |
| new adapter code | | about +150 (relay as a rig `Transport`, wire options) | about +190 (`ChatProvider` + 3 stub traits) |
| **net** | **2,108** | **about −1,300** | **about −200** |

Typed tool inputs through schemars could cut more of `tools.rs` (2,452 lines) with either; the crate audit left it unmeasured.

## 3. Design

```
table_loop (ours: turns, floor, fights, cuts)          side agents (ours, H6)
      │ turn(prompt) / cut / settle                          │ on a table event
      ▼                                                      ▼
session task per agent (ours) ── drives ──► rig_agent::run::AgentRun   (sans-I/O: CallModel | CallTools | Done)
      │ CallTools → ToolSet (ours: engine tools, viewer bound)
      │ CallModel → rig Model = Responses wire (rig) + Transport (ours)
      ▼
RelayTransport ── body sorted ──► phone ──► ChatGPT       (direct / record / replay / fake: same trait)
```

### 3.1 The session task (ours, about 250 lines)
One tokio task per agent, as now (0122). It holds the agent's `AgentRun`, steps it, and owns the rules the crate does not know:
- **Settle and stop (H3):** two different things, as today. When an answered call settles the turn (`settle_on`), the task answers the caller at once and keeps stepping the run in the background, so a later `remember` still lands (`road` and `pick` settle on `narrate` and do not stop). Only when the call is also in `stop_on` does the task stop stepping, after the rest of that response's calls ran, and close the run.
- **Cut (H4):** on cancel, every pending call gets the `NOT_RUN` text through `answer_all`, so the history stays a valid Responses history.
- **Hold (H5):** while `Transport::held` is true, the turn clock stops; the model call stays open.
- **Retries:** transport errors retry with backoff below the run; a refused sign-in surfaces as today's `sign_in_fix`.

### 3.2 The transport (ours, about 100 lines)
Our `Transport` trait stays the one seam: relay, direct, fake, record, replay. An adapter implements rig's `Transport<W>` for it: it takes the encoded request, parses the body, sorts it (N08), posts it, and hands back the reply's frames. Recording and replay stay where they are, keyed by the sorted body, so tests without a model (N13) keep their shape.

### 3.3 Side agents (ours, about 150 lines, H6)
A side agent is data plus one function:
- `name`, a prompt file, an optional rig model route;
- a trigger: which table event wakes it (the outbox the loop already writes);
- a view: what it reads, built from the seat-visible view only (N05);
- an output: the seat event it sends, and a deadline after which its answer is dropped.

Each run is one short `AgentRun` on the same transport, in its own task; it never holds the game lock across `await` and never blocks a turn. A stale answer (the event it answered is no longer the latest) is dropped. Side agents spend the human's ChatGPT plan, so each is off by default and switched on per table; the suggestions are the one exception, below. F31's preview is not one of them: it is read off the Narrator's own call (decision 0161, CON-125).

**The suggestions are on at a table with a human** (AGT-181; accepted by Stas on 2026-12-26 with nat20-app's `docs/picture-book-design.md` §7.1 and `docs/dock-field-state-design.md` §6). An all-AI table has none.
- **Why on:** they are for the player who doesn't know yet what may be said at such a table, and that player would never find a switch. The dock is drawn with their three rows in it.
- **What they cost:** one small call (`gpt-6.2-sol`, low, decision 0172; `gpt-6.1-terra` before it) at each open question out of a fight. A person sends about 32 to 35 lines in a game of the Mill, against about 600 calls for the whole game. When the player comes back from the sheet to the same moment, the same rows are sent again with no call; when the story goes on after the Narrator's line, one call is lost. Each reads about 2,500 tokens and none from the cache: OpenAI caches up to the end of a call's last message, and every question's message ends differently. `usage.jsonl` counts them apart, as `suggest:<handle>`.
- **Trigger:** the Narrator's line to the player, out of a fight. His turn goes on after it, with a call that adds nothing: 3.4 to 11.4 s at 12 of the 13 questions of the live scene below, and no tool was called in it. When the question opens, the rows are there or nearly so; if the story went on meanwhile, they are dropped and written again.
- **View:** what an AI player in the human's seat would read: the character's card (in a Russian game with its Russian voice) and sheet, what the character sees, the last story lines the player was shown, and the rows of the last three questions, so the same move isn't offered again (Vera, 2026-12-26: "the third time I prop up the miller, who never asked"). No tools. It stands in the prompt pack beside the others and is woken over the agent wire like them (`wake` of kind `suggest`, a session of its own for each question), so it thinks where they think: at the table, or on the player's device. The leak scan reads its input as that player's.
- **Output:** `suggest` on the seat wire: exactly three rows of at most 60 characters, or none. Each row is the character talking, in the first person and in the card's own voice (Stas, 2026-12-29): "What's the toll, ferryman?", not "Ask the ferryman about the toll". A sent row stands in the story as that character's words. None may be its own choice, in a moment that asks nothing of the character: it answers with a dash, and the record says `quiet`, apart from an answer that went wrong. Rows that are not there 15 seconds after the question are cut, and so are those the player answers before. The question never waits for it.
- **Prompt:** `prompts/suggest.md`, written by Astra (`gpt-6.3-astra`) from a brief of what the suggester reads and what the first live scene showed, with three edits of ours after a blind read by Vera (Stas, 2026-12-26). The three lines have no set order or kinds: all three may be words, or deeds. The first text asked for a deed, a line and "another way" every time, and Vera heard a form being filled in.
- **Record:** `suggestions.jsonl` in the run folder, one line a question: what was offered, or why nothing was, and what the player sent. No agent at the table reads it, and none but the suggester is told that a line was suggested (decision 0156). Off the table, Dina reads it scene by scene (`/dina moves <run>`, decision 0165): which rows were wrong on the page the suggester read, whether a row had offered the move the player then made in own words, and a note on how the player used them. `nat20-dev suggestions` counts both beside each version of the prompt.
- **Measured** (one scene of the Mill on `gpt-6.1-terra`, a scripted player at Bren's seat, 2026-12-26, the call still starting at the question): rows at 6 of 13 questions, 3.0 to 4.5 s after it; the other 7 were cut at 5 s. That is why the trigger moved to the Narrator's line. Then Stas's own game of the whole Mill, with Astra's prompt and that trigger (2026-12-26, Torva): rows at 17 of 25 questions, 2.5 s after it at p50 and 4.7 s at p95; 2 silences by choice; 6 cut at 5 s, though he answered none of those six before 29 s. That is why the limit is 15 s and no longer 5.

### 3.4 Rules that become prompts (H7)
F33, F34 and F36 leave table code. Their rule moves into the Narrator's or players' prompt files; what stays in code is only what the engine must check. This changes behaviour against TS, so it lands after CON-55.

## 4. Scale and limits
- Per game: 1 Narrator, 2 to 3 players, 0 to 4 side agents. A full all-AI Mill was 603 calls (CON-46). The real ceiling is the ChatGPT plan's 5-hour window (a full all-AI Mill is about 15 to 25% of it); side agents add calls, which is why they default to off, the suggestions at a human's table apart (§3.3).
- Cache: the baseline hit 87%. Bodies change shape once at the switch; the cache rebuilds within a run.

## 5. Order and gates
Each step names its lowest test layer (decision 0080).

| Step | When | What | Exit |
|---|---|---|---|
| R0 | now | this design and 0123 | Stas accepts |
| R1 | after CON-55 | rig behind our transport; one side agent, F29 suggestions | test without a model: a recorded call replays through the rig path; small live run: one scene with suggestions on, rows, or silence by choice, at 9 questions of 10 or more, none later than 15 s after the question |
| R2 | with CON-56 | the Narrator and players on `AgentRun`; `session.rs` loop, `body.rs`, `stream.rs` go | scripted and replay tests; full all-AI Mill run PASS with AI turn p95 ≤ 10 s and narration p95 ≤ 6 s |
| R3 | after R2 | tracing through rig's telemetry and an OTLP exporter | one run's Langfuse trace shows the same spans and usage as today's |
| R4 | after R1 | F30, F35 as side agents (F31 was built without one, decision 0161); F33, F34, F36 as prompt text | small live run per feature |

No dual path outlives the step that replaces it.

## 6. Trade-offs and risks
- **Churn.** rig breaks a 0.x minor every 2 to 3 weeks. We pin `=0.47.x`, take one bump PR a month (Rule 9's 30 days), and keep our surface to three types: `AgentRun`, `Transport<W>` and the Responses wire's options.
- **Unverified claims.** "Sans-I/O" and "dropping the future cancels everything" are the crate's words; R1 tests them on our relay before anything else moves.
- **Sorted keys.** rig sorts keys only while nothing in the tree turns `preserve_order` on. CI adds a check of `cargo tree -e features -i serde_json`.
- **Exit cost.** MIT, small surface: if rig stalls, the driver keeps working on a vendored copy, and our pre-R2 loop is in git history.
- **Not taken from rig:** its agent builder's own loop, memory stores, vector stores, its tool dispatch table. The table owns those meanings.

## 7. Revisit when
- rig breaks `AgentRun` or `Transport<W>` twice in one quarter, or stops releasing for 6 months;
- agents must talk to each other outside the table loop (then AutoAgents' actors are the candidate);
- the loop moves to the phone (variant 4b), where the harness is Swift.

## Sources
- rig-core 0.47.2 and rig-agent 0.47.2 sources (crates.io), `driver.rs`, `wire.rs`, `providers/chatgpt`, `providers/openai/responses_api`, `rig-agent/README.md` ("The run protocol").
- autoagents-core and autoagents-llm 0.4.0 sources (crates.io), `chat/mod.rs`, `lib.rs` (`LLMProvider`), `backends/openai.rs`, `agent/direct.rs`, `agent/hooks.rs`.
- The crate audit of 2026-12-11 (project files, "Rust crates to cut our code") and the deletion audit "Code to delete after CON-56".
