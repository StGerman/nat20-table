---
type: Milestone
title: "The table in Rust"
description: "The table becomes one Rust binary with the engine called in process: no npm, no JS, one toolchain; the seat wire contract-first with generated Swift types; no number until Stas gives one"
state: open
---

# Goal

The table that runs a game (seat server and QR, relay hub, Responses session, loop, Narrator and player agents, seat tools, packs, tracing) and the tools around it (`play`, `bench`, `runs`, `pack`, `audit`, `prompts`, `tasks`, `gen`) are Rust. `npm`, `package.json`, `game/` and `packages/engine-client` are gone; the agents behave as they do today (Stas, 2026-12-06: goal "one language, Rust", start now with the freeze).

Design: `docs/design/rust-table-design.md`; decision `docs/decisions/0118-the-table-without-node.md` (both Proposed, table #634).

# Out

- New behaviour of any kind: the port changes no prompt, tool description, guard or retry. A change found worth making during the port is a row for after the cutover.
- The frozen page (decision 0113): not ported; it leaves with nat20-app PR 4.
- Running the table on the phone (design §3 goal c).
- A Mac starter app or a compiled TS table (design option A).

# Freeze

From the first merge of each row below to the cutover (CON-55), the TS code it ports takes no new behaviour; a bug fix lands in TS and in its Rust twin in the same thread:

- `game/src/seat-wire/` and `game/src/relay-wire/` from CON-49;
- `game/src/pack/` from CON-52;
- `game/src/table/` and `game/src/agents/` from CON-53, about 4 to 5 weeks.

Content files (`scenarios/`, `worlds/`, `characters/`, prompts' text) are not frozen, but a content row whose code lands in a frozen folder waits for the cutover and is built in Rust.

# Exit criterion

Each row names its lowest layer (decision 0080); design §7.2 says how tapes and requests are compared.

1. Both tables give the same seat events (whole values, a missing field equal to `null`) and the same model requests (every string exact, tool-schema key order kept) on the 5 scripted fixtures, the 7 recorded seat tapes and CON-46's recordings: test, no model.
2. The roll audit, the leak scan, the engine contract's `hello` hash and the seat wire hash are green on the Rust table: test, no model.
3. nat20-app builds against Swift wire types generated from `nat20-seat-contract`, with no hand-written seat message type left: test, no model.
4. An all-AI full *Silent Mill* on the Rust build, on `DirectTransport`, within 120 minutes, every roll cited: a full run.
5. Stas starts the table with `nat20 new` in a terminal and plays Mill scenes 1 and 3 from the iPhone on the same build, sitting down by the QR code it prints: a person.
6. `git ls-files` holds no `package.json`, `*.ts` or `*.mjs`, and CI has no `ts` or `page` job: test, no model.

# Tasks

In PR order (design §7.1). Each row's PR is one concern; the price is Yan's (design §8).

1. CON-46 B0: the TS table records every Responses request and answer; one all-AI full Mill recorded on TS main as the baseline; waits on nothing
2. CON-47 B1: the engine called in process; waits on nothing
3. CON-48 B2: `nat20-seat-contract`, typed `TableEvent` and `HumanPrompt`, Swift and TS generated; on CON-47
4. CON-49 B3: the Rust seat server, relay hub, QR, and the command line `serve`, `ls`, `qr`, `stop`, `new --replay`; on CON-48
5. CON-50 B4: the Rust Responses session and its transports; on CON-46, CON-48
6. CON-51 B5: tracing to Langfuse and `prompts pull/push`; on CON-50
7. CON-52 B6: packs, text scenes and `pack check`; on CON-47
8. CON-53 B7: seat tools, guards, choices, words, seat lines, state; on CON-52
9. CON-54 B8: the loop and the agents, the parity harness, and `new <adventure>`; on CON-49, CON-50, CON-53
10. CON-55 B9: `cargo xtask` for `play`, `bench`, `runs`, `audit`, and the cutover with exit rows 4 and 5; on CON-51, CON-54
11. CON-56 B10: TS removed, `tasks` in xtask, CI jobs go; on CON-55; closes after CON-60
    - CON-60: the map generator and the writers' content move to nat20-studio (decision 0127); after CON-56's PR that removes `game/`
12. CON-57 B11: the full upstream sync into the fork, the pin moved, every `UPSTREAM(CON-57)` mark gone; on CON-56 (Stas, 2026-12-10)

# Status

open, no number. Opened 2026-12-06 on Stas's two cards in the thread "Design moving the table to Rust" (goal one language, 23:19Z; now with the freeze, 23:21Z). Claude had recommended the compiled table (option A), then B0 to B3 now and the loop after the content milestones; Stas chose otherwise.

Price (Yan, design §8): 25 to 27 PRs, 41 to 56 thread-days, about 23 h of Stas's review (18 to 28), 7 to 9 weeks; cutover late January to early February 2027 if the exit pair passes the first time. Rows 4 and 5 cost one full run on the ChatGPT plan (15 to 25% of a Plus five-hour window, a guess) and about 0.75 h of Stas at the table.

What it moves: Cards become scenes rows whose code is in a frozen folder (MAP-42, AGT-164, AGT-165), CON-32, «Камень A», Arachas and the Mill wait for the cutover, 7 to 9 weeks. CON-34, CON-36 and AGT-149 finish on TS before CON-49 and CON-50 freeze their folders, or their rest is built in Rust.

These rows reach main only if table #634 (design and 0118) merges; this PR is stacked on it.
