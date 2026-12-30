# CLAUDE.md

This file guides Claude Code (claude.ai/code) when working in this repository.

## What this is

An AI-run D&D 5e game (2024 rules, SRD 5.2.1). An AI DM agent and AI player agents (the table's own Responses loop on ChatGPT, decision 0105), plus one human player, play through a text UI. Every rule is resolved by the Nat20 rules engine (`nat20_core`, upstream https://github.com/MadsWedendahlKruse/nat20, our long-lived fork https://github.com/StGerman/nat20), which this repo (https://github.com/StGerman/nat20-table) wraps in a typed JSON-lines API over stdio.

This file holds the rules and points to everything else. When it disagrees with a doc, this file wins and the doc gets fixed.

| Need | Read |
|---|---|
| What we are building and what "done" means | `docs/scope/demo-run-scope.md` (the Demo Run, frozen); `docs/scope/living-world-scope.md` (Milestone 9 on) |
| How the system is split and why | `docs/design/system-design.md` |
| What to do next: task list and milestone status | `tasks/` (one file per task, a folder per milestone; `cargo run -p xtask -- tasks`; legend in `TASKS.md`); before 2026-11-15, `docs/tasks-done.md`; order, gates and cost per milestone in `docs/roadmap.md` |
| Contract v1 behaviour (commands, events, errors, visibility) | `contract/protocol.md` |
| Why a decision was made, what was rejected, when to revisit | `docs/decisions/README.md` |

## Scope: the Demo Run

- **Format:** an AI DM, 1 human player and 2-3 AI players. Text interface, 1-2 hours.
- **Adventure:** *The Silent Mill*, an original one-shot (CC BY-NC 4.0, in nat20-studio): 4 level 2 pregens (Human Fighter for the human; Cleric, Wizard and optionally Barbarian for the AIs), 6 scenes, 2 goblin-and-wolf fights, a social hook, an exploration beat and an interrogation. SRD monsters only: Goblin Warrior, Goblin Boss, Wolf, Giant Rat.
- **Out of scope:** character creation and level-up, long rests, loot and shops, vision and darkvision, Hide and Stealth, grappling, Weapon Mastery, Heroic Inspiration, magic items beyond Potions of Healing, graphics, voice, more than one human, saving a campaign, subclasses.
- **Own hero (from 2026-12-14):** creation, level 1 to 2 and vision come back in for the human's hero: `docs/scope/your-own-hero-scope.md`.
- **Acceptance (scope §6):**
  1. One unattended playthrough with every character an AI player, and one played by Stas, each run Scene 1 to 6 in 120 minutes or less, on the same build (decision 0043).
  2. Every roll in the transcript appears in the engine log.
  3. No narration contradicts engine state or a character's inventory.
  4. AI player turn p95 is 10 s or less; DM narration p95 is 6 s or less: measured and reported; the optimisation milestone gates it.
  5. Every rejected decision recovers within 2 retries.
  6. A first-time player finishes using only `/options` and `/sheet`: checked in friends-and-family testing after Milestone 7.

## Litmus persona: Vera (Friends and Family)

Vera Sokolova, 54, is a literary translator with a MacBook Air (Apple Silicon) and her own Claude Pro and ChatGPT Plus subscriptions. She has never used Terminal, never played D&D, and reads novels in Russian and English for pleasure. She tolerates long prose and short explanations she asked for; she quits at install steps that mention Terminal or developer tools, at unexplained jargon and numbers, at being told she typed it wrong, and at losing progress. For any decision that touches install, onboarding, the table's words or the play experience, ask "would Vera get through this alone?" and say the answer. It is a litmus test, not a verdict: Stas decides.

Run the Vera test in the `vera` subagent (`.claude/agents/vera.md`; `/vera <file or text>`) with only the text a player would see: never a design doc, rationale or thread history. Required for new or changed card choices, a DM narration sample at each milestone exit, and changed TUI lines; recommended for onboarding and install steps, error and recovery text, the journal, and AI player lines. Quote her answer verbatim in the PR or thread; her fourth section says where it got dull and what made her smile, her fifth where she stopped believing. Cloud threads load repo `.claude/agents/` and `.claude/skills/` (since 2026-10-01). In a session that lists no `vera` agent, run a general-purpose subagent whose prompt is the body of `vera.md` plus the text, and say the verdict came from the fallback, which may still see CLAUDE.md.

## Dramaturg: Zoya Katz

Zoya keeps the quests connected and on the storytelling bible (`.claude/agents/zoya.md`; `/zoya board <world> | read <pack> | cards <pack> | …`). Run her before a new or changed pack, scene or card goes to Stas, and quote her board check in the PR or thread. Her bible is `bible/` in nat20-studio (`studio/bible/` here after `cargo run -p xtask -- studio`), changed only by a PR there, which merges on her read (decision 0127). Cloud threads: use the fallback described for Vera, with the body of `zoya.md`.

## Supply and tenders: Yan Metsuyan

Yan keeps the plan and what it costs: `tasks/`, `docs/roadmap.md`, scope and decision drafts, and edits nothing else (`.claude/agents/yan.md`; `/yan sweep | tender | scope <milestone> | roadmap | plan <milestone or task>`; decision 0065). Run a sweep before a milestone opens or closes and quote it in the PR. Cloud threads: use the fallback described for Vera, with the body of `yan.md`.

## Fact-checker: Dina Shuster

Dina reads a finished run's narration against the engine's record and highlights what contradicts it (`.claude/agents/dina.md`; `/dina check <run>`; decision 0110). `/dina moves <run>` reads the suggester, the three moves offered to the human, scene by scene, also while the game goes on (decision 0165): call the `dina` agent with `model: sonnet` for it, since the skill runs her on Haiku. Her flags are highlights, never a gate. A run analysis thread runs her first: `check`, and `moves` when a human played. Cloud threads: use the fallback described for Vera, with the body of `dina.md` and `model: haiku` (`sonnet` for `moves`).

## Game designer: Lev Neiman

Lev designs how the world carries what the party did, and reads cards and runs for whether it came back (`.claude/agents/lev.md`; `/lev design <milestone or topic> | play <pack> | trace <run>`). He writes only Proposed drafts in `docs/design/` and `docs/decisions/`, advises on refining a decision and challenges one when the record shows it works against the player (Stas decides), and sets the goals for a contract change and proposes it without editing the crate. Run `design` for a milestone's system design, then ask Zoya for the board with the draft among her files and take its player-facing lines to Vera, and quote both in it before it goes to Stas (decision 0069). Recommended: `play` on a new or changed pack or deck, `trace` on a milestone's exit runs. He never grades his own design: Vera, the narration judge and Stas's verdict stay independent of him. He runs on Fable only: never pass another model when calling him. Cloud threads: use the fallback described for Vera, with the body of `lev.md` and `model: fable`.

## References: Nina Perelman

Nina finds what a design choice stands on: Apple's guidelines, studies, articles, and how other apps and games do it, each link opened and marked as a rule, a study, advice or an example (`.claude/agents/nina.md`; `/nina <one design question>`). Run her, one question a run:

- before mockups or options for a new or changed screen, layout, control, motion or reading flow go to Stas;
- when Stas asks for references, or why a design is the way it is;
- when a choice rests on a claim nobody has sourced ("as in messengers", "players expect").

Give her the question and the options, never which one you prefer. Quote her finding and links beside the options, open the links you lean on, and make the recommendation yourself: Stas decides. A copy change, a bug fix, or a pattern our design docs already settle needs no run. She runs on Opus at low effort. In a session that lists no `nina` agent, use the fallback described for Vera, with the body of `nina.md`, `model: opus` and `effort: low`.

## Milestones

Status, exit criteria and task ids for each milestone are in `tasks/<folder>/milestone.md` (Milestones 1 to 11: `docs/tasks-done.md`). Work one milestone at a time, in order, unless the task list says a row is independent.

1. Fighter vs Goblin Warrior through the headless API (done 2026-10-16)
2. Repo split and contract v1 (done 2026-10-17)
3. Exploration and checks (done 2026-10-18)
4. The party: Cleric and healing, Human, items, pregens (done 2026-10-21)
5. Monsters (done 2026-10-23)
6. Agents at the table: one full scene with the DM agent, player agents and a human
7. Demo acceptance: one unattended all-AI playthrough and one played by Stas (done 2026-11-05: the Demo Run is closed on Stas's recorded run and an all-AI run on a later build, `docs/decisions/0059-demo-run-closed.md`)

Milestone 8 (upstream proposal) was dropped on 2026-10-18: upstream declines AI-authored contributions (`docs/decisions/0023-long-lived-fork.md`).

After Milestone 7 the order is 10, then 9. Milestone 10, Speed and polish, was done on 2026-11-01, closed on a `play:cheap` run with Stas at the table (`docs/decisions/0056-m10-closed-on-cheap-run.md`). Milestone 9, Living world (was Improvised play), was done on 2026-11-06, closed on two exit runs of *Fair in Wend* on one build, one all AI and one with Stas as a Hired Blade (`docs/decisions/0060-m9-closed.md`; scope `docs/scope/living-world-scope.md`, design `docs/design/m9-system-design.md`). Milestone 11, Word on the road, was done on 2026-11-08: the road remembers what the party did, within a contract and across contracts (scope `docs/scope/living-world-scope.md` §8, spec and design `docs/design/m11-system-design.md`, decision 0063). Milestone 12, Not a passenger, closed on 2026-11-14 without passing its exit; its own move was capped to a card's written choices, which decision 0083 removes. Order and cost in `docs/roadmap.md`.

## Design in brief

- **Core** (`nat20_core`) owns the rules. It lives in our fork: `upstream` mirrors upstream `main`, and `master` is that merged in regularly plus our own core changes (Rule 6; the branches were `main` and `demo` until decision 0120).
- **This repo** holds everything that is ours:
  - the API package: the contract crate and the server;
  - the game side: game loop, agents, text UI, prompts, maps; the scenarios, characters, worlds and lore are in nat20-studio, pinned by `content.lock`;
  - the data pipeline: Foundry structured fields and 5e-bits numbers into registry JSON.
- Two contracts:
  - the engine wire is ours and contract-first (Rule 1);
  - the registry formats are core's (upstream's plus ours on `master`), generated from core code, and we consume them as pinned by the core rev.

## Commands

```bash
cargo run -p xtask -- gen                 # regenerate everything from the contract crates: schema bundles, schema hash, wire hashes, Swift types
cargo run -p xtask -- check-breaking      # no breaking change against origin/main without a major bump (Rule 2)
cargo run -p xtask -- tasks [check|next <PREFIX>]   # the task list (CI job `tasks`)
cargo run -p xtask -- studio [--check]   # the writers' content: nat20-studio checked out into studio/ at content.lock
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --locked                       # unit tests, conformance fixture replay, visibility scan
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items   # doc comments build clean
cargo deny check                          # licences (Rule 7), advisories, bans, sources; config in deny.toml
cargo test --locked -p nat20-api-server --test conformance -- <fixture_name>   # one fixture
cargo run -p nat20-api-server             # the engine alone: JSON-lines on stdin/stdout, logs on stderr (the table runs it in process)
cargo run -p nat20-cli -- serve           # the table server; `nat20 new|ls|qr|stop` talk to it
cargo run --release --locked -p nat20-devkit -- play [<adventure>] [--seat phone]   # one live game, all AI or you in the Fine Print app, then its checks
cargo run --release --locked -p nat20-devkit -- audit|digest|check <run>   # the roll audit and leak scan, Dina's digest and check; `runs upload` sends runs
cargo run --locked -p nat20-devkit -- coverage [--exit]   # which SRD tier 1 entries the content places, against core's registries and the hold list (DAT-14); --exit is the v1.0 gate
cargo run --release --locked -p nat20-devkit -- pack places|load | prompts pull|push   # scene anchors, every pack loaded as the table does, the prompts' Langfuse sync
cargo run -p nat20-duel -- --seed 1 --fixture contract/fixtures/duel.jsonl    # re-record the seeded duel fixture after a deliberate behaviour change
```

Run `xtask gen` (and commit what changed), `check-breaking`, `tasks check` and the cargo checks above (fmt, clippy, test, doc, deny) before every push. Never push red.

## Layout

| Path | What | Edit by hand? |
|---|---|---|
| `crates/nat20-api-contract/` | Engine API contract: wire types only (serde + schemars). **Source of truth for the wire** | Yes, under Rule 1 |
| `crates/nat20-seat-contract/` | The table server's wires: seat, relay, `/admin` (CON-49). Wire types only, under `contract-pure`; fixtures in `contract/seat/` | Yes, under Rule 1 |
| `crates/nat20-table/`, `crates/nat20-cli/` | The table: the server of many tables by id, the game loop, the DM and player agents and their tools, the agent wire's table end, the link and QR; the `nat20` command line (design `rust-table-design.md` §5.3, §5.4) | Yes |
| `crates/nat20-runtime/` | The agent runtime (decision 0140): the agents' sessions and Responses calls, the prompt pack's reading, the relay hub, a phone's line over iroh. Runs in the table and on the phone, so it knows neither (CI job `contract-pure`) | Yes |
| `crates/nat20-phone/`, `tools/phone-lib/` | What the Fine Print app links: one table over iroh, its seat, pictures and agents, behind swift-bridge; the script that builds it for the iPhone, run by `phone-lib.yml`, which releases it as `phone-<commit>` | Yes |
| `crates/nat20-devkit/` | `nat20-dev`: one live game with its checks (`play`), the roll audit, Dina's digest and check, the runs upload, a terminal seat, the pack load and scene anchors, the tier 1 coverage check, the prompts' Langfuse sync | Yes |
| `crates/xtask/` | `gen` (everything generated from the contract crates), `check-breaking` (Rule 2), `tasks` (the task list) | Yes |
| `crates/nat20-ledger/` | Ledger for the living world: holders, entries, journal, trial balance against the owners' numbers. serde only, never the world (CI job `world-pure`, decision 0057) | Yes |
| `contract/protocol.md` | What a schema can't say: ordering, idempotency, lifecycle, the visibility table | Yes |
| `contract/fixtures/*.jsonl` | Seeded conformance transcripts: request line → exact response line | Yes |
| `contract/CHANGELOG.md` | Every contract change with its version | Yes |
| `generated/` | Codegen output (`xtask gen`): schema bundles, schema sha256, wire hashes, the app's Swift wire types, the phone library's Swift glue (`phone/`) | **Never** |
| `crates/nat20-api-server/src/adapter/` | The only code that imports `nat20_core` | Yes |
| `crates/nat20-api-server/src/` (rest) | Session log, roll and prompt ids, idempotency, projection, stdio loop, monster stat blocks | Yes |
| `content/registries/` | Our registry overlay, namespace `nat20_demo::` (needs U1, in fork `master`) | Yes |
| `prompts/` | The DM's and the players' prompts (`dm.md`, `player.md`), one Langfuse text prompt each (AGT-152); the pieces their pack adds (`dm-rules.md`, `player-rules.md`, `language.md`) and a wake's sentences (`briefing.md`), which a phone downloads with it (CON-97) | Yes |
| `contract/seat/goldens/` | The seat's recorded tapes and the screens, words and wire the Fine Print app is checked against (`ci/pull-goldens.sh` there); written by the TS page, gone with CON-56, so frozen until the app owns its words (N22); `xtask gen` stamps a changed wire hash into them | **Never** by hand |
| `crates/nat20-duel/tests/fixtures/` | Recorded games of the TS table the roll audit and the leak scan are tested on; frozen since CON-56 | **Never** |
| `content.lock`, `studio/` | The writers' content lives in [StGerman/nat20-studio](https://github.com/StGerman/nat20-studio) (CC BY-NC 4.0; decisions 0127, 0136): packs (`scenarios/`), worlds, characters (`characters/<id>/` with `build.json` and `character.md`, `characters/templates/`), portraits, lore, the bible and the map generator. `content.lock` names the studio commit this table is tested with; `cargo run -p xtask -- studio` checks it out into `studio/` (ignored), and `$NAT20_STUDIO` points the table at another checkout. A change to that content is a studio PR, then a PR here moving the lock (design `studio-content-root-design.md`) | The lock, by a bump PR; `studio/` **never** (edit it in nat20-studio) |
| `maps/` | Terrain meshes (`flat_arena.obj`, upstream's, MIT) | Yes |
| `arrivals/` | The arrivals book's written lines (`lines.json`): the clerk's questions, every answer the screen offers, his line and an objection for each, English and Russian by pronoun (AGT-182); his prompt is `prompts/clerk.md` | Yes |
| `tools/data-pipeline/` | Foundry → registry JSON translator, 5e-bits monster import | Yes |
| `docs/design/` | System design | Yes |
| `docs/decisions/` | Decision records: one file per decision, index in `README.md` | Yes; never rewrite an accepted one, supersede it |
| `docs/scope/` | Demo Run scope (accepted by Stas) | Only with Stas's agreement |
| `tasks/` | The task list: `<folder>/<ID>.md` per task, `<folder>/milestone.md` per milestone, `backlog/` (decision 0085) | Yes, per Rule 8 |
| `TASKS.md` | The task list's legend and rules | Only when the format changes |
| `docs/tasks-done.md` | Rows closed before 2026-11-15, the old change log, Milestones 1 to 11 | **Never** (frozen) |
| `docs/roadmap.md` | Milestone order, each gate, what waits on Stas, and the delivery numbers against the Milestone 11 baseline (decision 0065) | Yes, by Yan's `roadmap` |

## Architecture

```
Fine Print app ⇄ seat + relay wires ⇄ nat20-table: one game loop per table, AI DM agent, AI player agents
                                           │  in process: nat20_api_server::Engine, one thread per game
                                           ▼
       nat20-api-server ── uses ──► nat20-api-contract (wire types)  ──gen──► generated/ schema
              │ adapter/ only
              ▼
       nat20_core (git dep, pinned rev, StGerman/nat20 branch master)
```

- Dependencies point down only. `nat20-api-contract` depends on serde, serde_json and schemars and nothing else. `nat20_core` depends on nothing of ours. `nat20-runtime` and `nat20-phone` depend, of ours, on each other and the contract crates only.
- One table process (`nat20 serve`, or `nat20-dev play` for one game) holds many games; each game's engine runs on its own thread, since core's dice are per thread. The core registry is a process-wide global.
- The human's seat reaches the game loop only through one boundary: player-facing events out, player intents in. The seat wire (decision 0090) carries that boundary to the Fine Print app (StGerman/nat20-app), a native SwiftUI table on the iPhone and the Mac that builds its own screen from the seat's events. A remote seat, a second human or a client in another language reopens the wire (protobuf + Connect or AG-UI; `docs/decisions/0016-client-contract-deferred.md`). No client ever talks to the engine.

## Rule 1: contract first

Any change to what crosses the engine boundary (a command, field, event, error code, view type, or its meaning) goes in this order, in one PR:
1. Edit `crates/nat20-api-contract/`, and `contract/protocol.md` if ordering, idempotency, lifecycle or visibility changes.
2. Add or update a fixture in `contract/fixtures/` that shows the new behaviour.
3. Add a line to `contract/CHANGELOG.md` with the new version.
4. Run `cargo run -p xtask -- gen` and commit the generated files in the same PR.
5. Only then change server and client code until the fixtures pass.

- Never hand-edit a generated file. If generated output is wrong, fix the contract crate or `crates/xtask/` and regenerate.
- The contract crate holds wire types and their doc comments only: no logic, no helpers, no extra dependencies (CI job `contract-pure`). No custom `Serialize`/`Deserialize` impls except validated newtypes such as `V1`, each covered by a fixture.
- Define wire types only in the contract crate: never in the server, never by hand in Swift. Never put `nat20_core` types in the contract or re-export them through the API.
- Doc comments on contract types are the API documentation. Every type and field gets one.
- Schema shapes, each found while scaffolding:
  - Tagged enums use struct variants, never newtype variants. A tagged newtype variant becomes `$ref` plus sibling keywords, which generators (the Swift one included) misread.
  - Never put `#[schemars(required)]` on an `Option`. It drops `null` from the schema while serde still sends `null`.
- A PR that changes request or response handling in the server without touching the contract must say why the contract is unchanged.

## Rule 2: versioning

- `v` in every request is the contract major version. Within a major, changes are additive only: new commands, new optional fields, new event kinds, new error reasons. Clients ignore unknown fields and unknown event kinds.
- Removing, renaming, making a field required, narrowing a type, or changing a meaning is a major bump. It needs a migration note in `CHANGELOG.md` and a fixture for the change.
- Until v1 is published, `CONTRACT_VERSION` is `1.0.0-dev.N` and breaking changes are allowed without a major bump. `check-breaking` still lists them; each needs its `CHANGELOG.md` line.
- `hello` returns the schema sha256 and clients refuse to start on a mismatch. Never bypass that check.

## Rule 3: visibility is structural

- Before adding any field that describes a creature, roll, check or scenario, decide its view (DM, owner, other players) in the visibility table in `contract/protocol.md`.
- Hidden data lives only in DM and owner view types. Player-facing view types do not have the field at all: no optional "maybe hidden" fields.
- `projection.rs` is the only place that turns full state into a view. A player agent's tools bind `viewer` to that agent's own handle; an agent can never choose its viewer.
- HP, AC, DCs, roll targets (`against`), monster stat blocks, scenario data and DM reasoning never go into anything a player view can carry, including free-text `text` and `message` fields.
- Player agents see only their own sheet, personality card, what their character perceives, and their own notes. Never the scenario file, DCs, monster HP, DM reasoning or other players' sheets.

## Rule 4: the engine rolls

- Only the engine decides that a roll happens and resolves it. No command, tool or agent sets a roll result, a check outcome, damage or HP directly.
- Every roll has a session-unique id (`rN`) that is never reused or rewritten. Transcripts cite roll ids; the audit fails on any uncited, edited or invented roll.
- The DM agent picks checks from the scenario or the SRD DC ladder. It never rules success.
- Before the roll, the DM writes what a success and a failure bring in the fiction; the engine rolls, keeps the one the roll picked and records it. Rule 4 never limits what an outcome may be, only who rolls and rules it (decision 0083).

## Rule 5: the core boundary

- `nat20_core` is a git dependency pinned by `rev` to `StGerman/nat20`. Bump the rev only in its own PR, with the full suite green.
- Only `crates/nat20-api-server/src/adapter/` may `use nat20_core`. Core churn stays inside that module.
- The world crates `nat20-world` and `nat20-ledger` depend on serde only and never repeat a rule core has; a rule on a creature goes into core (decision 0057).
- Never work around a core rule in our code. If core is wrong or missing something, fix it in the fork (Rule 6) and pin to it.
- To develop against a local fork checkout, add `[patch."https://github.com/StGerman/nat20"] nat20_core = { path = "../nat20/core" }` to `.cargo/config.toml`. Never commit it.

## Rule 6: working in the fork (`StGerman/nat20`)

Upstream declines AI-authored contributions, so nothing goes upstream and the fork is ours for good (`docs/decisions/0023-long-lived-fork.md`).

- The fork's `upstream` branch mirrors upstream `main` exactly. Change it only by fast-forwarding it to upstream `main`.
- `master` is our engine branch and the fork's default: upstream `main` plus our core changes. Sync it by merging the fork's `upstream` into `master` in a `core: Sync upstream` PR (branch `core/sync-upstream`). Never rebase or force-push `master`, because nat20-table pins its commits by rev.
- PRs into `master` merge with a merge commit, never squash or rebase-merge. That keeps a pinned branch head reachable from `master`, and keeps upstream as a merge parent so the next sync doesn't re-conflict. A table pin may name an open core PR's head (stacked work); once that PR merges, the merge commit keeps the head reachable from `master`.
- `master` holds core and fork upkeep only: core code, registry JSON, core tests, plus the fork's CI workflows, `dependabot.yml`, `deny.toml`, `rust-toolchain.toml` and its own notes (`FORK.md`, `CONTRIBUTING.md`, `KNOWN-UPSTREAM-BUGS.md`, the README's fork note). Never the server, the contract, game code, CLAUDE.md, scenario data or lore.
- Generic SRD content (classes, species, spells, items) goes into core's own registry tree on `master`, with core's ids, as the Milestone 4 spec does. If upstream later adds the same id, the sync PR keeps one copy and says which. Content that exists only for our adventure goes into this repo's `content/registries/` overlay under `nat20_demo::`.
- Core never contains API vocabulary: session, viewer, projection, roll id, prompt id, request id, JSON wire, AI. Core stays a rules engine; anything about the API lives in this repo's adapter.
- Each core change gets its own branch off `master` (named by Rule 8) and a PR into `master`. Keep it close to the maintainer's patterns so syncs stay cheap:
  - registry JSON over code;
  - a test in `core/tests/`;
  - regenerated `assets/registries/.schemas` (his freshness test must pass);
  - when the PR adds or changes a rules feature, its row in `docs/PROGRESS.md` in his format (padded tables, implementation and test links, notes on what is missing); adventure-only content in our overlay gets no row;
  - `cargo test --locked` green.
- A bug found in upstream's own code, fixed or not, gets a row in the fork's `KNOWN-UPSTREAM-BUGS.md`, kept as its "Keeping it current" section says: in the core PR that found it, or for a bug found in a table PR, in a core PR linked from it. Nothing goes upstream.
- Keep his MIT `LICENSE` and commit history intact. Core commits take the normal attribution; the upstream-bound authorship convention is retired.

## Rule 7: content and licences

- The ruleset is 2024 (SRD 5.2.1). 2014 data only fills missing fields.
- Allowed sources:
  - SRD 5.1 and 5.2 (CC-BY-4.0), with attribution;
  - the A5E System Reference Document by EN Publishing, taken under CC-BY-4.0 with its attribution line, and only from the files published on a5esrd.com, never a5e.tools or the Level Up books; its rules are not 2024's, so SRD 5.2.1 wins where they meet (decision 0152);
  - Foundry dnd5e: **structured fields only**, from records tagged CC-BY-4.0. Never its text, art, pregens or 2014 packs;
  - 5e-bits numbers;
  - our own text;
  - a published work's ideas, lists and findings, the Wizards of the Coast books included, named and cited, with every description in our own words (the eight player motivations of the 2024 Dungeon Master's Guide in nat20-studio's `bible/player-archetypes.md`; decision 0145). Never the work's text, tables, examples or art;
  - fonts under the SIL Open Font License 1.1, each with its `OFL.txt` beside it (the map bake's in nat20-studio's `tools/mapgen/fonts/`);
  - sounds a model makes for us from our own words, under terms that let a sold game carry them: ElevenLabs Sound Effects and Stable Audio 3, both through fal. A list names each file's model, prompt and date. ElevenLabs' terms forbid giving a sound out as a file, so these lie in a private repository and the app's build copies them in; none goes into a public one (nat20-app `docs/picture-book-design.md` §8.2).
- Our writers' content is in nat20-studio under CC BY-NC 4.0, with a separate right for the game to use it commercially; an outside contribution there merges only under its `CONTRIBUTING.md` terms (decision 0136).
- Never download, scrape or ingest WotC books or D&D Beyond content, even with a purchased login. Never ship strong-copyleft (GPL, AGPL, LGPL-only, CC-BY-SA) code or data. Weak, file-level copyleft (MPL-2.0) is allowed only in an unmodified third-party crate, each named as an exception in `deny.toml` (decision 0022).
- Known data bugs:
  - 5e-bits applies the Goblin Warrior's extra 1d4 on every hit; the rule is Advantage only.
  - Ancient Red Dragon, Remorhaz and Will-o'-Wisp have scrambled ability scores in the SRD text; use 5e-bits for those three.

## Rule 8: tasks, PRs, CI

- `tasks/` is the only task list, one file per task (decision 0085): no GitHub issues and no TODO comments without a task. Every PR that closes or creates a gap edits that task's file in the same PR; a closed task keeps its file, and nothing keeps a change log. ID prefixes: API, ENG, MON, CHR, ITM, CHK, MAP, AGT, UPS, DAT, CON.
- Each task's front matter carries `pri` (P0 blocks a demo run, P1 needed for acceptance, P2 optional), `dest` (Fork, Ours), `size` and `state` (`todo`, `partial`, `done`, `wont-do`; `wont-do` counts as closed and its Status note says why); the legend is `TASKS.md`.
- When the last task of a milestone closes and its exit criterion holds, set `state: done` in its `milestone.md` with the date.
- One concern per PR. Write the PR description as Before / After / How.
- Stacked PRs (each one based on the branch of the open PR below it) are linked as a GitHub stack ([`gh stack`](https://docs.github.com/en/pull-requests/reference/stacked-prs-cli-commands)). Locally that is `gh stack submit` or `gh stack link`. A Claude session can't install the extension and has no GraphQL, so it uses the [REST API](https://docs.github.com/rest/pulls/stacks): `POST repos/{owner}/{repo}/stacks` with `pull_requests` listed from bottom to top, then `POST repos/{owner}/{repo}/stacks/{n}/add` for each new PR on top.
- No Claude code review (`/code-review`) runs unless Stas asks for one (decision 0137); a Copilot round is optional. Each finding raised, ours or Copilot's, is fixed or answered: a reply quoting the fix commit's message, or the reason it stays, with the Claude Code footer. A finding that is not a correctness bug may become a task instead of a fix (decision 0083).
- Merging (decisions 0125, 0137, 0173): comment `@codex review` on a PR and again after every push. Once `ci-ok` is green, the thread that opened a PR whose base is the default branch turns on auto-merge (squash here, a merge commit in the fork), never on a draft. A stacked PR gets it when its base becomes the default branch. The required check `stas-gate` (`.github/workflows/merge-gate.yml`, run from the base branch) passes a PR once Codex has reviewed its exact head with no findings and `ci-ok` is green, `docs/design/`, `docs/decisions/` and `docs/scope/` included: Stas's `/lgtm` on those may come after the merge, a design stays Proposed until he gives it, and a thread that needs his answer first leaves auto-merge off. A PR that touches `CLAUDE.md`, `AGENTS.md`, `.claude/` or the workflow files, or that has no such review, waits for Stas (a PR of Dependabot's commits only needs neither): he writes `/lgtm` in a conversation comment after reading it; one unedited `/lgtm` holds for the PR's life, even after later pushes, and deleting or editing every `/lgtm` takes it back (decisions 0126, 0133; `lgtm.yml` re-runs the gate); only his own, written in GitHub rather than through the Claude app, counts. If a PR collects five 🟠 review verdicts, `stas-gate` also holds it for a `/lgtm` of his posted after the fifth.
- Name PRs after their repo. A PR title is a lowercase repo prefix, a colon and plain English: `table:` for this repo, `core:` for the fork `StGerman/nat20` (`table: Character sheets (get_sheet)`). Branches are `<component>/<milestone>-<task-id>-<short-description>` in lowercase kebab-case, in both repos (Stas, 2026-11-02). The component is the part of the system the change is about: `core` (the fork), `ledger` (`crates/nat20-ledger`), `world` (`crates/nat20-world`), `table` (everything else in this repo: server, contract, game, content, docs, CI). Examples: `core/m9-eng-32-passive-checks`, `ledger/m9-con-17-ledger-crate`, `table/m9-con-16-living-world-scope`. Leave out the milestone or task id when the work has none (`table/branch-naming-rule`). Never the auto-generated `claude/...` session branch names. Closed milestone specs and accepted decision records that show `core/<topic>` or `table/<topic>` branches without a milestone and task id predate this rule and stay as written; this rule wins. Refer to PRs as `table #N` or `core #N`, never by a bare number; `upstream #N` names the closed upstream PRs and issue. Dependabot PRs and branches keep their own names.
- A PR that makes or changes a decision with real alternatives adds or updates its record in `docs/decisions/` (options with pros and cons, who decided, when to revisit) in the same PR.
- Never skip, disable or quarantine a test to get green. Never push an empty commit to retrigger CI.
- From 2026-11-15 (decision 0080), two things. Every exit row in a milestone scope or design first drafted from that date names the lowest layer that tests it: a test with no model, a live run smaller than the exit run, a full run, or a person. And when a full run fails from that date, its analysis says whether a test with no model could have seen it; if one could, the fix's PR adds that test, and the rerun the exit pair's rules require is still played.
- CI jobs: `contract-fresh`, `contract-compat`, `contract-pure`, `world-pure`, `tasks`, `rust-lint`, `rust-test`, `rust-test-arm64`, `visibility`, `deny`, `advisories` (not gating), and the weekly non-blocking `core-drift`; `ci-ok` passes only when every gating job passed or was skipped on purpose. The required checks are `ci-ok` and, from `merge-gate.yml`, `stas-gate` (decisions 0125, 0137). Each job's purpose is in design §5.3; why CI is shaped this way is decision 0022.

## Rule 9: dependencies

Stay current, behind a cooldown and hard gates, in both repos (`docs/decisions/0024-dependency-policy.md`). The config that enforces it is UPS-11 to UPS-15. Where a line below says "until UPS-n", the interim rule applies until that row is done.

- Dependabot runs weekly on cargo, npm, GitHub Actions and the Rust toolchain. In the fork it runs on `master`, which must be the default branch because Dependabot reads its config only there. It waits 3 days after a patch release and 7 after a minor or major one; Actions and the toolchain wait 7 days for any release. Security updates skip the wait and merge within 48 hours.
- Breaking means a new major, or a new minor of a 0.x crate (Cargo semver). Dependabot can't tell a 0.x minor from a 1.x minor, so the grouped cargo PR carries patch updates only, and each cargo minor arrives as its own PR.
- Grouped patch PRs, npm and Actions minor and patch PRs, and cargo minor PRs of crates at 1.0 or later are merged by Claude once CI is green, within 7 days.
- A breaking bump becomes its own `core:` or `table:` PR on a `core/deps-<crate>` or `table/deps-<crate>` branch with the code it needs, reviewed by Stas, adopted within 30 days. A crate held back longer needs a task saying why.
- Nothing merges on red. `cargo deny check bans licenses sources` gates PRs in both repos. `advisories` stays off the gate (decision 0022) and runs daily on a schedule; a red run gets a P0 row the same day. In the fork, deny covers `nat20_core`, not his GUI (UPS-13).
- Lockfiles are committed and builds run `--locked`. Our workflows pin Actions by commit SHA; upstream's own workflow files in the fork are left as he wrote them, so syncs don't conflict. Committed manifests take git dependencies only from our own repos, pinned by `rev`, never `branch`.
- The Rust toolchain is pinned to an exact stable release in `rust-toolchain.toml` in both repos. Each new release arrives as its own Dependabot PR after the 7-day wait. If CI is green on it unchanged, Claude merges it within 7 days. If the release needs lint or code fixes, Claude adds them to that PR and Stas reviews it (decision 0027).
- The crates whose types cross the core boundary (hecs, parry3d, uom, rerecast) reach this repo only through `nat20_core`'s re-exports (`nat20_core::<crate>`, UPS-15), so they move with the core pin and nowhere else. Never add them as direct dependencies.
- In an upstream sync, Cargo.toml keeps the higher version of each crate and Cargo.lock is regenerated with cargo, never merged by hand.
