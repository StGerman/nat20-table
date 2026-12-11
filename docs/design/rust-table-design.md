# The table without Node: a Rust table, or a compiled one

Status: Proposed. Stas picked goal (b), one language, so option B, on 2026-12-06 23:19Z (§9 question 1). Decision: [0118](../decisions/0118-the-table-without-node.md) (Proposed, accepted on merge). Stas answered §9 question 2 on 2026-12-06 23:21Z: start now, with the freeze of §8. Task rows in their own PR (`tasks/rust-table/`). Priced by Yan (cloud fallback) on main e229470, 2026-12-06.

## 1. What Stas asked (project chat, 2026-12-06)

1. "How would you build the system so that nat20-table needs no npm and no JS?"
2. Whether the migration oracle must match the seat wire byte for byte, and what that costs.
3. Who makes the QR code with the table's link.

## 2. Facts checked on main (e229470)

**What runs on Node today.** 25,793 lines of TypeScript in `game/src`, not counting tests:

| Area | Lines | What it is | Ported in B? |
|---|---|---|---|
| `table/` | 9,612 | the loop (`loop.ts` 2,970), seat tools (`tools.ts` 1,334), words, state, seat lines, the scripted seat | yes |
| `play/` | 4,342 | the dev harness: driver, verdict, runs, bench, upload | yes, as `cargo xtask` |
| `agents/` | 3,083 | Narrator (737), player (484), describe, suggest, `responses/` (1,029: session, stream, relay, direct and fake transports) | yes |
| `page/` | 2,918 | the browser seat, frozen by 0113, leaves with nat20-app PR 4 | no |
| `pack/` | 2,043 | packs, text scenes, place records, `pack:check` | yes |
| `check/` | 991 | narration audit, Dina's answers, the judge | yes |
| `seat-wire/` + `relay-wire/` | 1,148 | the phone's two sockets | yes |
| `ui/` + root files | 1,656 | words, tracing (Langfuse over OTel), usage, view | yes |

Tests: 13,074 lines in 71 files. `packages/engine-client`: 189 hand-written lines plus 6,240 generated. `tools/`: 1,501 (mapgen 1,071 renders SVG to PNG through Playwright Chromium; codegen 216; tasks 155). Rust today: 41,642 lines in 5 crates.

**Runtime npm dependencies:** Langfuse and OpenTelemetry (7 packages), `ws`, `zod`, `yaml`, `qrcode-generator`, and React for the frozen page. Dev: Bun, TypeScript, Playwright, `json-schema-to-typescript`.

**The model call.** Under 0105 (variant 4a) the table composes every Responses request and the phone carries it over the relay wire; `DirectTransport` posts from the Mac only for benches and all-AI runs. So "the ChatGPT client" in the table is a request composer, an SSE reader and a tool loop, not a sign-in.

**The engine.** `nat20-api-server` is already a library (`src/lib.rs`, `Server::handle_line`) with a 31-line stdio `main`. Core's registry is a process-wide global, so one game per process stays the rule either way.

**Wasm is not a way out.** Running the engine as wasm inside the JS table would remove the process boundary without a port, but core does not build for `wasm32-unknown-unknown` today: the check stops at `getrandom`, and `mlua` 0.12 with vendored Lua 5.4 is C code behind it. The engine stays native in every option.

**The wire to the phone.** The seat wire's types are zod in `game/src/seat-wire/schema.ts`; `TableEvent` and `HumanPrompt` cross it as untyped `looseObject`. The app gets only the wire hash and the table's words generated (`ci/pull-goldens.sh` writes `Wire.generated.swift`, `Words.generated.swift`); `SeatMessage.swift` is written by hand against the hash.

**The compiled table is already proven.** `bun build --compile` made the host one 92 MB file (glass table design, 2026-11-20). CON-20's hosted runs showed a signed Mac app starting that host and the engine from its bundle with no shell `PATH`. CON-21 (the DMG) went `wont-do` on 2026-12-05: who starts the table for an outside player is undecided and waits for the first one.

**The QR code already exists** (§6): `game/src/play/qr.ts`, CON-41, table #576, merged 2026-12-04.

## 3. Goals

The answer depends on which of these Stas wants. They are different prices.

- **(a) A friend installs and plays with no Node and no Terminal.** Vera's bar.
- **(b) One language and less glue for us.** No npm, no TS codegen, no `ts`/`page` CI jobs, one toolchain.
- **(c) Later, the whole table on the phone** (0105 option 2): no Mac at all.

## 4. Options

### A. The table compiled to one file, inside a Mac app
The current table, `bun build --compile`, bundled with `nat20-api-server` in a Mac starter app that launches both and shows the QR. Nothing is rewritten.
- Pro: (a) in 2 PRs, about 2 to 4 thread-days and 1 hour of Stas's review. No freeze.
- Con: tests run on Node and the app ships on Bun; the scripted scene played on the compiled binary in CI is the guard. Signing needs the Apple Developer account (99 USD a year), which is the real gate for (a) in every option.
- Con: does nothing for (b) or (c).

### B. The table rewritten in Rust, the engine in the same process
§5. One binary, no npm.
- Pro: (b) in full; the first half of (c).
- Con: about 45,000 lines of Rust and tests, 25 to 27 PRs, about 23 hours of Stas's review, 7 to 9 weeks, with `table/` and `agents/` frozen for 4 to 5 weeks of it (§8).

### C. Nothing now
- Pro: free.
- Con: Node stays a dev requirement; (a) still needs A when the first outside player comes.

## 5. Design of B

### 5.1 Shape

```
iPhone app ⇄ seat wire (WebSocket) ┐
iPhone app ⇄ relay wire (WebSocket)┤
                                   ▼
            nat20 (one Rust binary: crates/nat20-cli over the nat20-table library)
              seat server + QR · relay hub · Responses session (relay | direct | fake)
              loop · Narrator and player agents · seat tools · packs · tracing
                                   │ in-process call, contract types (no JSON on this hop)
                                   ▼
            nat20-api-server lib ── adapter/ ──► nat20_core
```

New crates, all ours:

| Crate | Holds | Depends on |
|---|---|---|
| `nat20-seat-contract` | seat wire, relay wire and the `/admin` messages of §5.4: serde + schemars, doc comments, `WIRE_VERSION`, hash. Wire types only, under the engine contract's purity rules (`contract-pure` covers both crates), with one more allowed dependency: the engine contract, because a seat event carries the engine's `Event` and an options list its `TurnBudget` (`game/src/table/types.ts`) | `nat20-api-contract`, serde, serde_json, schemars |
| `nat20-table` | the library: seat server, relay hub, Responses session, loop, agents, tools, packs, tracing | the two contracts, `nat20-api-server` lib, tokio, tokio-util, axum, reqwest, qrcode, opentelemetry-otlp (§5.3) |
| `nat20-cli` | the `nat20` binary: the commands of §5.4 (`clap`); `serve` runs the library's server, the others call its `/admin` routes | `nat20-table`, `nat20-seat-contract`, clap, reqwest |
| `xtask` | `play`, `bench`, `runs`, `pack`, `audit`, `prompts`, `tasks`, `gen` | `nat20-table` |

`game/prompts/*.md`, `scenarios/`, `worlds/`, `pregens/`, `content/` stay files, read at start as today.

### 5.2 The rules, as they stand after B

- **Rule 1.** The engine contract stays the boundary: the table calls `Session::handle(Request) -> Response` with the contract crate's types. The stdio binary stays for the conformance fixtures, the audit tools and anything outside. The seat wire becomes contract-first too (`nat20-seat-contract`), which it is not today. Generated outputs: the JSON Schema bundles and hashes, and the Swift types for the app (below). TS output goes.
- **Rule 3.** `projection.rs` stays the only place that makes a view; a player agent's tools bind `viewer` to its own handle, as in `game/src/agents/player.ts` today.
- **Rule 4.** Unchanged: the engine rolls, the transcript cites roll ids, the audit reads the engine log.
- **Rule 5.** Only `adapter/` uses `nat20_core`. The table depends on the server's library, never on core.
- **Swift types are generated, never hand-written.** `cargo xtask gen` emits `Wire.generated.swift` from `nat20-seat-contract`'s schema (a small emitter for the shapes we use, or `typeshare`, after `cargo deny` checks its licence). `SeatMessage.swift` and the hand-written event shapes in the app go. `TableEvent` and `HumanPrompt` get real types on the way, which is most of B2's size.
- **Agents over determinism.** The port changes no behaviour: same prompts, same tool descriptions, same guards and retries. Nothing the agents judge today becomes a rule in Rust.

### 5.3 Many games in one process

Stas asked (2026-12-06 23:25Z and 23:27Z) whether the port should start with running sessions in parallel, and what Rust's usual way is to serve many sessions by id.

**What runs in parallel today.** Separate runs already do: each `npm run play:*` is its own process with its own engine, the seat listener takes a free port (`listen(0)`), and run folders are named by time. Two runs on one Mac need two processes and nothing else. What one process cannot do is hold two games, and the table server cannot outlive a game (CON-32).

**What core allows in one process.** The registries are read-only globals loaded once (`LazyLock`), so games can share them. The dice generator is `thread_local!` (`core/src/components/rng.rs`), and so is the reference recorder, so two games on one thread would share one generator and one seed. `mlua` is built with its `send` feature, so the script engine can cross threads. The rule that follows: **each game's engine session lives on its own OS thread**, reached by channels.

**The shape, as the Rust community usually builds it** (tokio's own guidance, Alice Ryhl's "Actors with Tokio"):

- One `axum` server on `tokio` for HTTP and both WebSockets, routing by table id (`/table/{id}/seat`, `/table/{id}/relay`); `axum`'s WebSocket is `tokio-tungstenite` underneath.
- Each game is an actor: one task that owns the loop's state and takes messages on an `mpsc` channel; nothing else touches that state, so there are no locks around it. §7.4 refines the inside: the loop, its agent sessions and tools are tasks on the server's runtime that share the state behind a lock held only between `await`s.
- A registry `HashMap<TableId, mpsc::Sender<…>>` hands each connection to its game's actor.
- The engine session runs on its own `std::thread` per game (above), with a request channel and a reply `oneshot`.
- Shutdown by `JoinSet` and a `CancellationToken` (`tokio-util`).
- No actor framework (`actix`, `ractor`, `kameo`): plain tasks and channels are the documented practice and add no dependency.

Decided by Stas, 2026-12-06 23:31Z ("продано"): plain `tokio` tasks and `mpsc` channels on the "Actors with Tokio" pattern, no actor framework.

**When.** Not a step before B0: it unblocks nothing today, since runs already go in parallel as processes, and the shared limit is the ChatGPT plan's five-hour window (a full all-AI Mill is a guessed 15 to 25% of it), not the table. It is a property of the port at almost no extra cost: CON-47 puts each engine session on its own thread, CON-49 routes by table id, CON-54 makes the loop an actor. CON-32 (the server outlives a game) then becomes a small step on top, after the cutover.

### 5.4 Tables from the terminal

Stas asked (2026-12-06 23:33Z) for a command line that starts a session straight from the terminal and shows its QR code, as the binary `nat20` in a package of its own (23:34Z: «просто nat20 и отдельно для него репу nat20-cli», 23:35Z: «или как минимум отдельный пакет»). It is the crate `crates/nat20-cli` in this workspace; a repository of its own would pin `nat20-table` by rev and need a pin bump for every table change the CLI ships, and the crate can move out later at no cost to its code. Stas picked the crate on a card, 2026-12-06 23:35Z. Subcommands by `clap` (derive; MIT or Apache-2.0):

| Command | What it does |
|---|---|
| `nat20 serve` | Starts the server (§5.3) in this terminal and keeps it running; prints where it listens. |
| `nat20 new <adventure> [--lang ru] [--seat phone\|ai]` | Asks the running server for a new table; prints its id, its `fineprint://` link and the QR code. `--replay <seat-wire.jsonl>` instead plays a recorded tape to the phone, with no model. |
| `nat20 ls` | The tables the server holds: id, adventure, state, whether a phone is seated. |
| `nat20 qr <id>` | Prints that table's link and QR code again. |
| `nat20 stop <id>` | Ends that table: its game stops as an operator stop, and its run folder is written as today. |

- **How the client reaches the server.** Over HTTP on `127.0.0.1` only, at `/admin/...` on the same `axum` server. `nat20 serve` writes its port and an admin token to a file only the user can read (`~/.nat20/server.json`, mode 0600); the other commands read it. A phone on the home network never reaches `/admin`.
- **Who prints the QR code.** The server builds the link (§6); `new` and `qr` print what the server returns, so the link still exists in one place.
- **What `ls` shows.** Nothing a player view could not carry (Rule 3): no scene, no hidden state.
- **When.** `serve`, `ls`, `qr`, `stop` and `new --replay` land with CON-49, since a replayed tape needs no loop; `new <adventure>` lands with CON-54, when a game can run. The dev harness (`cargo xtask play`) stays for benches and runs with a profile; `new` is how a person sits down.

### 5.5 What is dropped, not ported

The frozen page and its React build (0113; deleted with app PR 4 before B ends), `packages/engine-client`, `tools/codegen` (replaced by `xtask gen` and a Rust breaking-change check), Playwright (mapgen moves to `resvg`), the `ts` and `page` CI jobs.

## 6. Who makes the QR code

**Whoever builds the `fineprint://` link prints it**, so the link exists in one place and everything else only draws it.

- **Today:** the TS table. The link is built in `game/src/play/listener.ts` (`fineprint://table?…`, address, port, token), and `game/src/play/qr.ts` prints it in the Mac's terminal with `qrcode-generator` 2.0.4 (MIT): half blocks, explicit dark-on-light colours so it reads on a light or dark terminal, a four-module quiet zone; `qr.test.ts` decodes it back with `jsqr`. Nothing to do.
- **In A:** the table still builds and prints the link. The Mac starter app reads that line from the table's output and draws the same link on screen with Core Image (`CIQRCodeGenerator`); it never builds a link of its own.
- **In B:** the Rust seat server builds the link and prints it with the `qrcode` crate (MIT or Apache-2.0, passes `cargo deny`), `unicode::Dense1x2` with the same colours and quiet zone; its test decodes it back with `rqrr`.

## 7. Migration order and oracle

### 7.1 Order (Yan's price, §8)

| PR | What | Pays off alone? |
|---|---|---|
| B0 | A recorder: the TS table writes every Responses request and answer of a run, so runs can be replayed with no model | yes: replayable runs for any bench |
| B1 | The engine called in process: a typed `Session::handle`, `catch_unwind` at the boundary | yes, small |
| B2 | `nat20-seat-contract` with typed `TableEvent`/`HumanPrompt`; Swift and (until cutover) TS generated from it | yes: the app stops hand-writing the wire |
| B3 | Rust seat server, relay hub, QR, and `nat20 new --replay <tape>` that plays a recorded seat wire to the phone | yes: show a game on the phone with no model |
| B4 | Rust Responses session: request bodies, SSE, tool loop, relay/direct/fake transports | no |
| B5 | Tracing to Langfuse over OTLP; `prompts pull/push` | no |
| B6 | Packs, text scenes, `pack check` | no |
| B7 | Seat tools, guards, choices, words, seat lines, state | no |
| B8 | Loop, scripted seat, Narrator, players, describe, suggest; the parity harness runs both tables | no |
| B9 | `cargo xtask` for `play`, `bench`, `runs`, `audit`; cutover: Rust is the default, one exit pair on it | no |
| B10 | TS removed; mapgen on `resvg`; `tasks` in xtask; CI jobs go | no |

Seat wire and Responses session first, loop last, as proposed. B0 to B3 are worth having even if B stops there.

### 7.2 The oracle: compare what the reader reads

Byte-for-byte comparison of the seat wire is not needed and is expensive: `JSON.stringify` and serde differ in key order, number form (`1.0` and `1`), unicode escapes and `null` against a missing field, none of which the phone sees. Matching them is days of work and a test that fails on noise.

1. **Seat wire (the phone reads values).** Parse both tapes and compare whole values, every field, with a missing field and `null` counted as the same. Not the screen goldens' subset rule (only the golden's keys): between two tables an extra field is a change in behaviour, as `own: true` on an engine event shows a line at once instead of holding it for its narration.
2. **Model requests (the model reads text).** Compare as values too, with one stricter part: every string exact (instructions, tool descriptions, input items). Key order needs no compare of its own (Stas, 2026-12-11): every body goes out with its object keys sorted, on both tables and on the phone (§7.3), so equal values are equal text up to number form. Whitespace and number form do not matter: OpenAI parses the body before the model sees it. Yan asked for full byte equality here; values with exact strings is what is compared, and an exit pair checks the rest.
3. **Determinism.** Both tables run with the scripted seat and the fake Responses server answering from B0's recordings, so both get the same answers and the event sequences must match.
4. **Separately, as today:** the roll audit, the leak scan, the engine contract's `hello` hash and the seat wire hash.

### 7.3 CON-50: the Responses session in Rust

Accepted by Stas, 2026-12-11 07:11Z, with his changes of 07:05Z to 07:10Z (keys sorted everywhere, below). The source is `game/src/agents/responses/` (1,260 lines). Nothing changes behaviour but that key sort, which both tables take: same retries, same settle and stop rules, same usage records.

**Shape.** One module `nat20_table::responses`, one task per agent session.

```
caller (CON-54's loop)                      session task (one per agent)              transport
SessionHandle::turn(msg, purpose) ──mpsc──► queue of turns, in order ──post(body)──► relay | direct | fake
   ◄── oneshot: TurnResult, early on settle    history, tool loop, retries     ◄── Call { items, done }
SessionHandle::cancel()  ── CancellationToken of the latest turn
                                             ToolSet::run(name, args) (CON-53's seat tools)
```

- **`SessionHandle`** is `TurnSession`: `turn(message, purpose)` sends a `Turn` on the session's `mpsc` with a `oneshot` for the answer and a `CancellationToken`, and the task takes turns one at a time, so the history grows in order (TS `queue`). The answer goes out early when a tool in `settle_on[purpose]` succeeds; the loop then drains and writes the usage record as `drained`. A tool in `stop_on[purpose]` ends the loop with no further call, after the rest of that response's calls have run; settle and stop both count only a call that was not refused, and both read the result's `settles_as` before the tool's name. `cancel()` cancels the latest turn; a timeout or cancel answers the caller at once, and the loop stops at its next step, as in TS.
- **The turn's clock** (TS `clock.ts`) is a `select!` on `sleep` and the transport's `held: watch::Receiver<bool>`: held stops it, released starts it over. No phone is a pause, never a timeout.
- **`Transport`** is a trait: `post(body, cancel) -> Call`, `held()`, `sign_in_fix()`. `Call` and `CallItem` (`Data`, `Restart`) are the ones `relay.rs` already has; `CallEnd` gains `message` and `resets_at`. Five transports:
  - `RelayTransport`: `RelayHandle::call`; held while the hub is not `Ready`.
  - `DirectTransport` (developer tool, never shipped): `reqwest` streaming, the token file of `NAT20_CHATGPT_TOKEN_FILE`, refresh before an expired JWT and once after a 401, with the two guards of `direct.ts`: a token this transport was just issued is never refreshed again before a call (a clock running ahead would spend the rotating refresh token on every call), and a refresh runs only while the file still holds the rejected token, so sessions that got a 401 together share one refresh (a `tokio::sync::Mutex` around it); the 429 reset time from the body, the `x-codex-*` headers or `retry-after`.
  - `FakeTransport`: scripted answers, for unit tests.
  - `RecordingTransport` and `ReplayTransport`: read and write the TS `responses.jsonl` and `.jsonl.gz` as they are, keyed as TS keys them (below), so a run recorded by either table replays on the other. The replay keeps `record.ts`'s rules: calls with one key answer in turn (a retry after a 500 posts the same body again), a call the recorded run aborted streams what it streamed and waits to be cut, and as many calls as the recording has gaps in its numbers may match nothing and are held the same way.
- **`ToolSet`** is a trait the caller hands in: the tools as `FunctionTool`, and `run(name, args) -> ToolResult { text, is_error, settles_as }`. The session answers an unknown tool and arguments that are not JSON with the TS texts word for word; checking arguments against the tool's shape is the tool's (CON-53).
- **Errors** are one enum, `TurnError`: `Cancelled`, `Timeout`, `LoginExpired { fix }`, `UsageLimit { resets_at }`, `PlanNotEligible`, `ConnectionLost`, `Refused { status, code, message }`, `Closed`, mapped from `CallEnd` exactly as `errors.ts` does (retry 1, 4 and 16 s on 0, 429 and 5xx; the plan's two stop codes never retried).
- **Usage and tracing.** `TurnRun` and the `usage.jsonl` record are ported field for field (the run report reads both tables alike), with `api_equivalent_usd`'s price table. Tracing is a `TurnSink` trait that does nothing until CON-51.

**The body: keys sorted everywhere (Stas, 2026-12-11).** Every request body goes out with its object keys sorted, tool parameter schemas and input items included, on all three hops:
- **Rust**: `serde_json::Value` sorts by default; `preserve_order` stays off (it would flip key order for every `Value` the workspace writes, the hashed schema bundles among them). The relay contract's `body` stays a `Map`.
- **TS**: the body is passed through one sort before it is posted (the `sorted` that `record.ts`'s `requestKey` already uses). That is a behaviour change in a frozen folder, so it lands in TS and in Rust together, in PR 1.
- **The phone**: `RelayWire.swift` already reads `body` into a dictionary and writes it again; it writes it with `JSONSerialization`'s `.sortedKeys`, a one-line app PR with PR 1 and an app test. The phone's order only has to be the same from call to call, for the prompt cache; the oracle compares what the table posts, never what the phone writes, so Foundation's sort need not match ours.

**The order.** The tables send keys in code-point order (UTF-8 byte order), the order `serde_json`'s `BTreeMap` already keeps; TS sorts with a code-point compare, not `sort()`'s UTF-16 one, which differs for a character at or above U+E000 next to one outside the BMP. JS puts integer-like keys (`"2"`, `"10"`) first, in numeric order, whatever order they are added in, so no TS object can send them in code-point order: no body carries one. Every key we send is an API field, a tool name or a schema property; CON-53's tools PR checks every seat tool's schema for an integer-like key. What it costs: (a) one reset of the prompt cache on the first run after the change; (b) a tool's parameters reach the model in alphabetical order, not the order they were written in. A rough scan of the zod schemas finds four DM tools whose order changes, none of which puts a reasoning field before an answer (e.g. `say`: `to, text` becomes `text, to`); PR 1 lists every changed tool exactly, and a field whose place matters is renamed to sort where it should. Output items come back from the stream and go into the next call sorted the same way; every string stays exact (arguments, encrypted reasoning), and `forHistory`'s field drops are ported as they are.

**The request key.** `ReplayTransport` finds a call by the sha256 of its body as JSON with keys sorted, as `record.ts` does. Rust writes it the way `JSON.stringify` writes that rebuilt object: integers with no `.0`, the same escapes, and the same key order, which is not `BTreeMap`'s: keys that are array indices (`"2"`, `"10"`) first in numeric order, then the rest by UTF-16 code unit (`sort()`), not by UTF-8 byte. That keeps it the key every recording already has, the CON-46 baseline's included. That key is also the oracle for values: a Rust body with no recorded match is a request that differs. Since the key sorts, it cannot see key order, so the parity test also compares the exact text of every body Rust posts with the text TS posted. The synthetic recording carries keys whose UTF-16 and code-point orders differ.

**How CON-50 is checked with no loop.** CON-54's harness compares whole games; until then a session can be compared alone.
- **Session replay.** A recording is split into each agent's chain of calls (each call's input starts with the one before it, its output after `forHistory`, and its tool outputs). A Rust session is fed the chain's user messages, a `ToolSet` that answers each `call_id` with its recorded output, and `ReplayTransport`. Every body it posts must find its recorded match by key (values, strings exact); the body text compare above checks the order.
- **In CI:** a small synthetic recording written by a TS test over `FakeTransport` (made-up instructions and tools, so prompt edits never touch it): text only, one tool, parallel calls, a settle, a stop, a retry after a 500, a relay restart, a reasoning item, a float and non-Latin text in a schema. It is not a scene, so Stas's 12-07 ruling (no scene fixture in CI) holds; question 1 below.
- **On demand:** `cargo run -p xtask -- responses-oracle <responses.jsonl.gz>` on the CON-46 baseline (603 calls), with its result quoted in the PR.

**Dependencies.** `reqwest` `stream` plus TLS, which the workspace's `reqwest` has none of today: `rustls` with the `ring` provider and the system's roots (not `aws-lc`, whose OpenSSL licence is off the list, and not `webpki-roots`, whose CDLA is), the exact features settled by `cargo deny` in PR 2; `flate2` (MIT or Apache-2.0, backend `miniz_oxide`: MIT, Zlib or Apache-2.0) for `.gz`; `base64` for the JWT's expiry. Every one is checked against `deny.toml` in its PR.

**PRs.** PR 1 (about 1,100 lines): types, body, SSE reader, session task, clock, errors, usage, the fake, recording, replay and relay transports, session replay with the synthetic recording, and the TS twin of the key sort; no contract change. With it, nat20-app's relay writes `body` with `.sortedKeys` (a few lines of Swift and a test). PR 2 (about 600 lines): `DirectTransport` and `xtask responses-oracle` with the baseline result.

**What I'd revisit.** If the JS number form ever misses a body (a float such as `1e21` in a schema), the key falls back to a parsed-value compare in the oracle only. If a model is ever seen to answer worse on a sorted tool, its fields are renamed to sort in the order wanted.

**Decided by Stas, 2026-12-11 07:11Z («все да»).** The synthetic recording runs in CI (made-up prompts, never a scene), and the work goes in the two PRs above, `DirectTransport` second.

### 7.4 CON-54: the loop, the agents and the parity harness

Accepted by Stas, 2026-12-11 07:11Z, with his change of 07:05Z (no thread of its own per game). The source: `game/src/table/loop.ts` (2,970 lines, some 270 `await`s), `state.ts` and `transcript.ts` (CON-53's last two PRs, which wait on this page because they need its threading), `scripted.ts`, and `game/src/agents/` (`dm.ts`, `player.ts`, `describe.ts`, `suggest.ts`, `preview.ts`, `language.ts`). Nothing changes behaviour: same wakes, same order, same retries and stops, same run folder.

**Shape: each game is a task on the server's runtime, with its state behind a lock.** Stas, 2026-12-11: no thread of its own per game.

```
axum server (one multi-thread tokio runtime)
  registry: TableId → Table ─── GameHandle (mpsc) ──► game task: TableLoop (the loop's async code)
  SeatHandle, RelayHandle (CON-49 actors) ◄─ channels ─┐   ├── Arc<GameState> (std Mutex inside)
  /admin/tables, /table/{id}/seat|relay                 ├── agent sessions (§7.3), tokio::spawn
                                                        └── ToolSet: seat tools on the same Arc
                                              engine thread (CON-47's Engine), request + oneshot
```

- **From outside, a game is an actor**, as decided on 2026-12-06 (§5.3): the registry holds a `GameHandle`, an `mpsc::Sender<GameMessage>` (`Stop`, `Status`), a `CancellationToken` and the game task's `JoinHandle`. Seat and relay traffic keep going through CON-49's `SeatHandle` and `RelayHandle`; the game holds clones of both. Nothing outside the game touches its state.
- **Inside, the loop and its agent sessions are ordinary tasks** on the server's multi-thread runtime, and the game's state (`GameState`, TS's `TableState`, a name the admin wire already uses) is an `Arc` with its mutable parts in a `std::sync::Mutex`. `Promise.all` becomes `join_all`, and a tool a session calls mid-turn locks, changes the state and unlocks, as its TS twin changes it between two `await`s.
- **No lock crosses an `await`, and none nests.** clippy's `await_holding_lock` (default on; CI runs clippy with `-D warnings`) refuses a guard held across an `await`, so a lock is only ever held in synchronous code and no task waits on it for long. Only `GameState`'s public methods lock, the helpers they call take `&Inner` or `&mut Inner`, and nothing that can wait (a tool, an engine call) runs while the lock is held. What a change tells others goes out in the same locked stretch, as TS keeps a change and its emits in one synchronous stretch (`state.ts`): inbox lines, seat events and transcript lines are pushed, never awaited, onto the game's one outbox (an unbounded `mpsc`) while the lock is held, and one task of the game writes them out in that order. So the agents, the human and the transcript see every change in the one order the changes took the lock. Async methods (`narrate`, `speak`, `flush`, `commit`) lock, make their change and its pushes, unlock and then await (decision [0122](../decisions/0122-a-rust-game-is-tasks-sharing-one-state.md)).
- **Where it differs from Node.** In Node one game's code runs one piece at a time; here two of a game's tasks can run at once on two cores. Each change to the state is whole (under the lock), but two changes made at once land in whichever order takes the lock first. The stretches where that can happen are the ones that run AI players at once (below): TS already commits summaries and hands in seat order, and in a replay the answers are released one at a time in the recorded order, so a tool's change follows its answer. The tasks are `Send`, so the same code also runs on a `current_thread` runtime, where woken tasks run one at a time in the order they woke, as Node runs them: the parity harness runs each game that way, so its comparison is deterministic. On the server, a race between two players' answers can end either way, as it already does on TS, where it hangs on which answer arrives first. A stretch where the harness still sees two changes in a different order commits in seat order, as TS's `collect` and `commit` do. Since the harness runs one thread, a unit test on the multi-thread runtime checks the outbox rule: many barks and a narration at once against one `GameState`, after which every agent's inbox, the seat's events and the transcript hold the changes in the same order.
- **`Promise.race` keeps its losers running.** `select!` drops the branch that loses, and `Promise.race` does not: in `bark()` the losing wake still ends its own turn, runs its `catch` (which may end the run) and writes its usage record. So every raced wake is a spawned task, the race selects on its `JoinHandle` by reference, and the loser is awaited later, as TS's `done` is. The races in `loop.ts`: `bark()` (wake against cut), `quiet()` (the bark against the grace timer, whose loser is only a timer) and §7.3's turn clock.
- **§7.3 is unchanged:** a session is a spawned task, and `ToolSet` is `Send + Sync` (the seat tools hold the game's `Arc`).
- **Time is real time**, as in TS: the 8 s bark cut, the 5 s reaction grace and the turn clock are `tokio::time`. A paused test clock was rejected: it jumps ahead whenever the game waits on the engine thread, so barks would be cut that TS never cuts. Replayed answers come at once, so at the default timings no timer fires in a parity run, on either table. The harness runs default timings only; the `loop.test.ts` cases that shorten a timer to test the cut itself (`reactionGraceMs: 20`) stay unit tests on each table, never compared across them, since there two clocks race real work. Wall-time fields (`wall_ms`, `line_ms`) and the transcript's `at` are left out of every comparison.
- **Ends.** `nat20 stop` and a server shutdown cancel the token: the loop stops as an operator stop at its next step and writes the run folder as TS does. A panic in the loop task becomes its `JoinError`, which the registry sees on the game's handle; a panic in a session task becomes that task's `JoinError`, so the loop watches every session task's handle, and a `JoinError` or a turn's dropped `oneshot` ends the run as TS's `catch` does ("the loop failed"). Either way the table shows as failed. The run folder keeps what was written so far (most files are appended line by line), but `session-log.jsonl` is exported from the engine at cleanup (`engine.ts`, `loop.ts`), not appended. So the game's own supervisor, the task that spawned the loop and holds the engine handle and the run folder, owns cleanup: it awaits the loop's `JoinHandle`, and on every end, a panic included, it exports the session log from the engine (alive on its own thread, CON-47) and writes the run's end before it lets the engine go. A harness test panics a tool after a roll and checks the folder's `session-log.jsonl` holds that roll.

**Why not the other two shapes.** (1) Each game on its own OS thread, single-threaded inside with `Rc` and `RefCell`, as Node is: the closest port of `loop.ts`, rejected by Stas on 2026-12-11. (2) One task that owns the state and serves tool calls from a channel at each `await`: no lock, but each of the some 270 `await`s has to become a `select!` that also serves tools, which is a rewrite of the loop rather than a port, and the order in which tools run would differ from TS.

**`nat20 new <adventure>` (Rule 1).** `TableSource` in `nat20-seat-contract` gains `Adventure { adventure, language?, seat? }` (seat `phone` default, or `ai`) and `TableKind` gains `Adventure`: an additive change, with a fixture in `contract/seat/`, a CHANGELOG line and regenerated Swift. The server reads the pack (CON-52), starts the game task and returns the table and its link as for a replay; the CLI prints the QR code as today.

**The parity harness.** One xtask command, `cargo run -p xtask -- table <setup.json> <run-dir>`, plays a game on the Rust table and writes the run folder. One TS test, `game/test/loop-parity.test.ts`, plays the same setups on the TS table in process and compares the two folders by §7.2: `inputs.jsonl` (what each seat was given) and the seat events as values (null equals missing), `transcript.jsonl` without `at`, `session-log.jsonl` exactly (same engine, same seed), `usage.jsonl` without timings. A setup names the pack, the seed, the seat and the agents; its first line is the case it stands for. Three layers:
1. **Scripted, in CI.** The 5 committed fixtures (`m3_trail`, `m5_yard`, `m7_adventure`, `m7_adventure_ai`, `m7_narration`) must come out of the Rust table as they are, plus the setups of `loop.test.ts` and `campaign-loop.test.ts` that write no fixture (talk rounds, hands, barks, cards, the road, campaign days, level-up), compared table against table. The scripted DM and player policies (`scripted.ts`, `game/test/scripts.ts`) are ported once, in `nat20_table::scripted`, and chosen by name in the setup.
2. **Model agents, in CI, with no model and nothing committed.** The TS table plays one short setup with its real model agents over a stand-in model: a fake transport that answers each call with tool calls from a fixed policy in the test. It records the run (`--record-calls`) into a temporary folder; the Rust table replays that recording (§7.3's `ReplayTransport`). Every body Rust posts must find its recorded match by key (equal as values, strings exact; §7.2), and the two run folders must match as in layer 1. The recording is made fresh on each CI run on the code it compares, so a prompt edit never breaks it, and it holds no scene text of ours beyond what the pack gives the agents (Stas, 2026-12-07: no scene fixture committed).
3. **A real recording, on demand.** `xtask table --replay <responses.jsonl.gz>` replays a recorded all-AI run. CON-46's baseline matches only the code of 2026-12-06, because prompts have changed since and a call is found by its body; question 2 below.

The 7 seat tapes are part of exit row 1 through `nat20 new --replay`, which plays them on both tables already (CON-49, `seat_fixtures.rs`); a tape holds no model answers, so it cannot drive a loop.

**Races.** Three places run AI players at once: scene summaries and talk-round hands (`Promise.all`), and barks. TS makes the first two deterministic on purpose (`collect`, then `commit` in seat order). Barks are not: the first bark line heard wins the floor and cuts the others as `beaten`, so in a replay, where every answer is there at once, the winner is whichever answer the runtime reads first. The rule for layers 2 and 3: the replay on both tables releases answers in the order the recording ended them (an answer waits until every call that ended before it in the recording has been answered or cut). That is one change to TS's replay in `record.ts`, harness tooling and no game behaviour, so the freeze allows it. In layer 1 the scripted policies answer without waiting, and both Node and the harness's `current_thread` runtime run woken tasks in the order they woke them. The ordered comparison is the gate: if a run still shows an order race, the run fails, and the report adds a per-speaker comparison of that stretch only to say which race it was. The fix then goes to the release order, never to the comparison.

**PRs, in order.**
1. CON-53 PR 7: `state` and `transcript` on the game model above (about 1,100 lines).
2. CON-53 PR 8: the seat `tools` as a `ToolSet` (about 2,000 lines), after CON-50 PR 1.
3. CON-54 PR 1: the game task and `GameHandle`, the scripted seat and policies, the loop's scenes, exploration and fight turns; the harness with `m3_trail` and `m5_yard` (about 2,500 lines).
4. CON-54 PR 2: talk rounds, the floor, hands, barks, reactions, surrender; `m7_*` fixtures (about 2,000 lines).
5. CON-54 PR 3: cards, the road, campaign days, rests, level-up; the setups that write no fixture (about 1,800 lines).
6. CON-54 PR 4: the model agents (`dm`, `player`, `describe`, `suggest`, `preview`, `language`) over CON-50's session; layer 2 (about 2,000 lines).
7. CON-54 PR 5: `nat20 new <adventure>` under Rule 1, and layer 3 on a fresh recording, its result in the PR (about 600 lines).

**What I'd revisit.** If the harness shows an order race inside a game that a seat-order commit does not settle, that stretch runs its tasks one at a time (a semaphore of one per game), never the whole server.

**Decided by Stas, 2026-12-11 07:11Z («все да»).** The stand-in model recording is made on each CI run and never committed (layer 2). Row 1's "CON-46's recordings" becomes one fresh all-AI Mill recorded on TS main when CON-54 PR 5 is ready (one run on the plan, a guessed 15 to 25% of a five-hour window) and replayed on Rust from the same commit.

## 8. Price (Yan, cloud fallback, calibrated on 565 merged PRs)

| | A | B |
|---|---|---|
| PRs | 2 | 25 to 27 |
| New lines | small | about 45,000 (Rust from 41.6k to about 86k), then minus about 47,000 lines of TS |
| Claude thread-days | 2 to 4 | 41 to 56 |
| Stas's review | about 1 h, plus 0.5 h on a Mac account with no Node | about 23 h (18 to 28), five milestones' worth |
| Calendar | 3 to 5 days after the Apple account is active | 7 to 9 weeks, cutover late January to early February 2027 |
| Exit | the scripted scene on the compiled binary, Stas opens the app with no Node | CI parity on 5 scripted fixtures, 7 seat tapes and B0's recordings; then an all-AI full Mill on `DirectTransport` (15 to 25% of a Plus five-hour window, a guess) and Stas plays scenes 1 and 3 from the iPhone (about 0.75 h) |
| Freeze | none | `table/` and `agents/` from B7 to cutover, 4 to 5 weeks; `pack/` from B6, `seat-wire/` from B3 |

**Exit rows and their lowest layer (decision 0080).**

| Exit row | Lowest layer |
|---|---|
| A: the compiled table plays the scripted scene in CI with no Node installed | a test with no model |
| A: Stas opens the Mac app on an account with no Node and plays from the phone | a person |
| B: both tables give the same seat events and model requests on the scripted fixtures, the seat tapes and B0's recordings (§7.2) | a test with no model |
| B: roll audit, leak scan, both hashes green on the Rust table | a test with no model |
| B: an all-AI full Mill on the Rust build | a full run |
| B: Stas plays Mill scenes 1 and 3 from the iPhone on the same build | a person |

**Why B needs a freeze.** Since 11-28, 39% of merges touched `table/` or `agents/`, about 620 lines a day. Over 7 to 9 weeks that churn is as large as the port, so a port without a freeze never catches up. The freeze holds back Cards become scenes, the registries, «Камень A», the Godmother and the Mill by the same 7 to 9 weeks. CON-32 (seat wire v2) and AGT-164 rewrite exactly what B2, B3, B7 and B8 copy, and should land on TS first. AGT-151 (the baseline run on TS) should run first, or the exit pair has nothing to compare with.

**Ongoing cost of B.** tokio, axum, reqwest, opentelemetry, resvg and qrcode are 0.x or move fast; under Rule 9 each 0.x minor is its own PR for Stas, about 1 or 2 a month.

**For (c), B is needed but not enough.** Still left after B: the iOS FFI, bundled content, core's compile-time geometry path (a fork change), the global registry, and keeping the Langfuse secret off the phone: about 8 to 12 more thread-days. 0105 names the trigger: OpenAI ruling out calls a server composes on a player's token, which is still unchecked. The cheap probe now is a 1 to 2 thread-day spike: the engine as an iOS static library replaying the contract fixtures in the simulator.

## 9. Recommendation and questions for Stas

Claude's recommendation: if the goal is (a), take A; it gives Vera the same install for about 1.5 hours of review instead of 23 and two months, and the gate is the Apple account, not Node. If the goal is (b) or (c), B is the right shape, but after the current content milestones, with B0 to B3 first because each pays off alone.

1. **Which goal: (a) install with no Node, (b) one language and less glue, or (c) later the whole table on the phone?** Answered: (b), Stas, 2026-12-06 23:19Z. So B, and A is not built.
2. If B: does it wait until after the current content milestones, or start now with `table/` and `agents/` frozen for 4 to 5 weeks? Answered: now, with the freeze, Stas, 2026-12-06 23:21Z (Claude had recommended B0 to B3 now and the loop after the content milestones).
3. If (c) is on the horizon: run the 1 to 2 day iOS engine spike now, before anything else of B? Not asked: the goal is (b).

## 10. What changes in the docs if B is accepted

- Decision 0105 says the table stays "on Node, with its tests"; 0118 supersedes that sentence, not the variant (the phone still carries the call).
- Decision 0113's consequence that the page's reducer writes the goldens ends with the page, as 0113 already plans.
- CLAUDE.md: the Commands block, the Layout table and the Architecture drawing change at cutover (B9/B10); "one engine process per game session" becomes "one game per table process".
