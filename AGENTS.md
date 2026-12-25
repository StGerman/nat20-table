# AGENTS.md

Codex reads this file when it reviews a PR here. `CLAUDE.md` holds the rules for writing and merging, and says where everything lives; this file holds only what a reviewer should flag that CI (fmt, clippy, tests, `xtask check-breaking`, `tasks check`, `cargo deny`) does not.

## Code Review Rules

Report a finding only when it changes what the game does, breaks a rule below, or would turn CI red, and name the input or path that triggers it. Each rule below is P1. Never flag style, wording, PR size, or a choice already recorded in `docs/decisions/`, `contract/protocol.md`, an accepted design or scope, or the PR's Before / After / How. A gap that has a file in `tasks/` or answers `not_implemented` is not a finding.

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

- Only `crates/nat20-api-server/src/adapter/` uses `nat20_core`. Flag a rule worked around here instead of fixed in the fork, a core rev bump mixed with other work, a git dependency pinned by `branch` or taken from a repo that isn't ours, a committed `.cargo/config.toml` patch, and a direct dependency on hecs, parry3d, uom or rerecast. `nat20-world` and `nat20-ledger` depend on serde only.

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
