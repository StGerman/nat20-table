# AGENTS.md

Codex reads this file when it reviews a PR here. `CLAUDE.md` holds the rules for writing and merging, and says where everything lives; this file holds only what a reviewer should flag that CI (fmt, clippy, tests, `xtask check-breaking`, `tasks check`, `cargo deny`) does not.

## Code Review Rules

Do a full engineering review first: correctness, concurrency, error handling, resource leaks, security. The rules below add what this repo needs; they never narrow that review. Name the input, path or interleaving that triggers a finding. Breaking a rule below is P1, except under Keep it simple, which is P2.

Do not flag style, wording or PR size, or a gap that has a file in `tasks/` or answers `not_implemented`. A choice accepted in `docs/decisions/`, `contract/protocol.md` or a design is settled: flag code that departs from it, and a concrete failure it causes, not the choice itself. The PR's own description settles nothing.

### Races, retries and lost state

Trace these when a PR touches `crates/nat20-table/` (the loop, seat, relay, journal, referee, server), the engine thread or anything that spawns a task. For each `await`, ask what another task, a second device or a dropped connection can change before it returns.

- Flag a check and the act it guards split by an `await` or by two lock takes (epoch, open wake, whose turn, pending ask), and a stale handler that goes on after a newer `hello` took the table over.
- Flag a future that can be dropped or cancelled halfway (a closed socket, `select!`, a timeout) and leaves a half-made change, a slot stuck as running, or a message nobody sends again; and a spawned task whose panic or error nobody sees.
- Flag a retry, resend or replay that applies an effect twice or answers a different request; two enders of one wake, turn or fight; and a wait with no way out when its sender is gone.
- Flag events delivered out of order, twice, or to a reader whose cursor was not moved (a companion away, a scene change, a resume), and partial changes kept when a later step fails.
- Flag a concurrency test that relies on a sleep or on scheduling luck.

### Architecture

- Dependencies point down only: the contract crates know nothing of ours, `nat20-world` and `nat20-ledger` depend on serde only, no client or agent reaches the engine except through the game loop. Each table is plain `tokio` tasks and `mpsc` channels with one owner per piece of state, each engine on its own thread, and no actor or agent-loop framework beyond what a decision names.
- Flag a second owner or second copy of state that can drift from the first, a second way to do what a module here already does, and a rule or fact moved into a layer that should not know it.
- Flag a PR that makes a new choice with real alternatives (a new dependency, protocol, store, thread or process, or layer) without a record in `docs/decisions/`, and say which simpler alternative it does not answer.

### Keep it simple

- Flag, with the shorter version named: an abstraction with one user (a trait with one implementation outside tests, a generic with one type, a wrapper that only forwards), an option, flag or parameter nobody sets, code for a case that cannot happen, a compatibility path nothing reads, and dead code the PR leaves behind.
- Flag a function the PR makes hard to follow: several jobs in one body, or deep nesting an early return would remove. Judge what the PR adds, not what was there.
- Do not ask for a new abstraction to remove a small repetition.

### Contract first (Rules 1 and 2)

- Wire types live only in `crates/nat20-api-contract/` (the engine) and `crates/nat20-seat-contract/` (seat, relay, agent, `/admin`), with a doc comment on every type and field, and no logic, helpers or other dependencies. Flag a wire type defined anywhere else, a `nat20_core` type in a contract, a newtype variant in a tagged enum, or `#[schemars(required)]` on an `Option`.
- A change to what crosses a wire updates, in the same PR, its fixture (`contract/fixtures/` or `contract/seat/`), a `contract/CHANGELOG.md` line with the new version, and what `xtask gen` makes. Flag a hand edit to `generated/`, `contract/seat/goldens/` or `crates/nat20-duel/tests/fixtures/`, and anything that weakens the `hello` hash check.

### Who sees what (Rule 3)

- A player view never carries HP, AC, a DC, a roll's `against`, a stat block, scenario data or the Narrator's reasoning, not even inside free text or as an optional field; enemy health reaches players only as a band. Flag a new creature, roll, check or scenario field without its row in the visibility table, a view made outside `projection.rs`, and an agent able to pick its own viewer.
- An AI player sees only its own sheet, card, notes and what its character perceives. Flag a prompt, tool or wake that hands one the scenario, another's sheet, or which seat is the human.

### The engine rolls (Rule 4)

- Only the engine decides that a roll happens and what it gives. Flag any command, tool, agent or test helper that sets a roll, a check's outcome, damage or HP; a roll id (`rN`) reused or rewritten; a transcript line that cites no roll; and the Narrator ruling success. The Narrator writing, before the roll, what a success and a failure bring is allowed (decision 0083).
- A number the Narrator says comes from the engine or the ledger. Flag a prompt or code path that lets it invent one.

### The core boundary (Rules 5, 6 and 9)

- Only `crates/nat20-api-server/src/adapter/` uses `nat20_core`. Flag a rule worked around here instead of fixed in the fork, a core rev bump mixed with other work, a git dependency pinned by `branch` or taken from a repo that isn't ours, a committed `.cargo/config.toml` patch, and a direct dependency on hecs, parry3d, uom or rerecast.

### SRD 5.2.1

- Check every change to a mechanic (d20 tests, Advantage, criticals, damage, HP and healing, death saves, rests, conditions, actions, movement, initiative and surprise, cover, spells, stat blocks) against SRD 5.2.1, and name the SRD section in the finding. The 2024 rules win; 2014 data only fills a missing field. A natural 20 or 1 decides only an attack roll (and a death save by its own rule). If you are not sure what the SRD says, report nothing.
- Known data bugs: the Goblin Warrior's extra 1d4 needs Advantage; Ancient Red Dragon, Remorhaz and Will-o'-Wisp take 5e-bits ability scores.

### Tokens and the table server

- No ChatGPT token on a wire, in a run folder, a log, a Langfuse trace or an error's text; the seat, relay and admin tokens stay apart, and the relay refuses the seat token and any socket that sends an `Origin`. Flag a path that leaks or merges them.
- A dropped phone pauses a table, never ends it. Flag a turn lost or played twice on resume, a tool call applied twice after a replay, or an AI that takes the human's turn.

### Content, tasks and tests

- The writers' content lives in nat20-studio, pinned by `content.lock`; flag a pack, world, character or bible change made here instead of there. No WotC book or D&D Beyond text, no Foundry text or art, A5E only from a5esrd.com, no GPL, AGPL, LGPL-only or CC-BY-SA code or data (Rule 7).
- Flag a skipped, ignored or weakened test; a fixture that depends on an unseeded roll; a test that calls a real model or account; a TODO with no task in `tasks/`; a change to `docs/tasks-done.md`; and an accepted decision rewritten instead of superseded.
- Every line a player sees exists in English and Russian, and the Russian says «ты» to the player and calls the DM «Рассказчик». Flag a player-facing line in one language only.
