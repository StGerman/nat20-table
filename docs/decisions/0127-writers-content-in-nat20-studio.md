# 0127. Writers' content moves to nat20-studio together with the map generator

- **Status:** Proposed; supersedes in part [0011](0011-content-licensing.md) and [0018](0018-original-scenario.md) (our content under CC-BY-4.0, kept in this repository)
- **Date:** 2026-12-12
- **Decided by:** Stas, thread "Evaluate a writers' repo for world content", 2026-12-12 08:08Z, four answers to the proposal's questions: "Move the writers' content together with mapgen at CON-56"; "Zoya's read plus the green review enough"; "Yes, they move with the text"; "Do not allow commercial usage! But public yes." Claude recommended the first three. Merging accepts those four answers, and the mechanism in the Decision section as Claude's design for them. The licence's name, the tools' licence and the contribution terms under "Open, for Stas" are Claude's proposals and stay open until he answers them.

## Context

Stas's card of 2026-12-11 already sends `tools/mapgen/` to a new repository, nat20-studio, at CON-56, as the home for the map generator, art and editors. The map generator reads `worlds/wend/map.json` and `margin-notes.json` and writes `worlds/wend/sheets/` and `chapter/`; moved alone, its input and its output stay in another repository.

Facts checked on `main` e3aa04d:

- From 2026-11-12 to 2026-12-12, 48 of 341 commits touched `scenarios/`, `worlds/`, `lore/` or `pregens/`, and 37 of those 48 changed code in the same commit. The content format still moves with the code.
- The Rust table reads content through path variables: `NAT20_REPO` (`nat20_table::pack::repo`), and in `nat20-api-server` `paths.rs` `NAT20_DATA_DIR`, `NAT20_WORLDS_DIR`, `NAT20_PREGENS_DIR` and `NAT20_MAPS_DIR`.
- `run.json` marks a run dirty when the content checkout's commit differs from the build's (`nat20_table::run_record`).
- No released binary loads a pack today: `release.yml` ships `nat20-api-server` and the two checks, and pack check was dropped on 2026-12-11 (F21); a pack that cannot be read is refused when it loads.
- About 18 crate files use the real Silent Mill, Fair in Wend and Wend as test fixtures.
- The storytelling bible is under `.claude/skills/zoya/references/`, a design path, so every change to it waits for Stas's `/lgtm` (decisions 0125, 0126).
- The rules a writer must follow (the word list, the form of address, naming, the thesis, the length of a beat) and the story factory's format are in no repository.
- `NOTICE.md` publishes `pregens/`, `maps/`, `worlds/`, `scenarios/` and `lore/` under CC-BY-4.0, and this repository is public.
- nat20-app and the fork hold nothing a writer owns: the app has no pictures and pulls its words from this repository at a pinned commit; the fork's registry is rules data, mostly upstream's, read from one root.

The goal it serves is BUILD, "a stranger can build it": a writer should meet a repository of text and pictures, with no Rust and no contract rules.

## Options

### A. The content moves in the CON-56 step, with the map generator
- Pro: one move, one link pass, one new repository; the TS table is gone by then, so one table reads the content; the map generator keeps its input and output beside it.
- Con: a format change after the move is two PRs and a pin bump, and one that the old reader refuses needs three steps in a fixed order (see the Decision); an exit run's build becomes two commits.

### B. The content moves now
- Pro: writers get their repository at once.
- Con: it lands in the middle of the CON-55 cutover and the own-hero work, which both rewrite content paths; at last month's rate about 37 changes a month would each need two PRs; the frozen TS table would need a shim.

### C. The map generator moves alone; the content stays here for good
- Pro: no pin, no second checkout for the table.
- Con: the map generator reads and writes across repositories; a writer still meets a Rust workspace.

## Decision

A. `scenarios/`, `worlds/` (text, records and pictures together), `lore/`, the characters (`pregens/`, or `characters/` once decision 0116 is built) and the storytelling bible move to nat20-studio in the same step as `tools/mapgen/`, with their history. That step is CON-60, and CON-56 closes after it.

- **How the table reads it:** a file `content.lock` in this repository names the studio commit the table was tested with; CI and `nat20-dev` check studio out at that commit; one content root gives the server its worlds, its characters and the pack it is asked for, in place of `NAT20_WORLDS_DIR`, `NAT20_PREGENS_DIR` and the pack lookup under `NAT20_REPO`. `NAT20_MAPS_DIR` keeps pointing at this repository's `maps/`, and `NAT20_DATA_DIR` still names the pack being played. A git submodule and a download at build time were rejected: the first fails silently when nobody updates it, the second bakes content into the build.
- **How studio is checked:** studio's CI loads every pack with a `nat20` built from the table commit studio names. That needs two things that do not exist yet and are part of CON-60: a command that loads a pack with no model and reports its refusals, and a released build of it, carrying the arena from `maps/` if loading a scene needs it.
- **A format change the old reader refuses** lands in three steps, so neither repository is ever red: the table learns to read both forms and a build of it is released; studio names that build, converts, and the table's pin moves; the table drops the old form.
- **The bible:** once outside `.claude/`, a change to it merges on Zoya's read and the 🟢 review, without Stas's `/lgtm`. Zoya still cannot change it herself: an amendment she proposes is a PR somebody else opens.
- **Pictures** move with the text: a place record and its picture change in one PR.
- **Licence:** studio is public, and the content in it does not allow commercial use. Which licence says so is open point 1.
- **What stays here:** `docs/design/`, `docs/decisions/`, `docs/scope/`, `contract/`, `tasks/`, `game/prompts/` whole (moving the Narrator's voice parts is a later question, not decided here), and the test arena `maps/flat_arena.obj`. A new quest starts as a brief in studio; a design doc is written here only for what the scene, person and place files cannot say.
- **Before the move**, in this repository: a writers' page at the root and the bible's new place.

## Consequences

- CON-60 carries the move, the map generator's included, in the Rust table milestone; CON-56 closes after it. The repository can start private, so the open licence points hold back only the day it goes public.
- An exit run's build (decision 0043) is the table commit and the studio commit; `run.json` records both, and a run is clean only when the studio checkout sits at the commit in `content.lock` with no changes.
- The licence line changes wherever it says our own content is CC-BY-4.0, in the PR that moves the content and not before. The rule is every such hit of `git grep -i 'CC-BY'` in this repository, in nat20-app and in the moved files. Among them: Rule 7, the Scope line and the Layout table in CLAUDE.md, `NOTICE.md`, `README.md` and `docs/design/system-design.md` here; the `licence` field of each pack's `adventure.json` or `campaign.json`, the `_comment` lines of the world's JSON files and the folders' `README.md` files in the moved content; the Credits screen, `README.md` and `docs/brief.md` in nat20-app, by an `app:` PR. Statements about the SRD and about other people's data stay.
- The bible's new place changes `.claude/agents/zoya.md`, the zoya skill and CLAUDE.md's Dramaturg section in the PR that moves it: the path she reads, and the line that an amendment waits for the producer.
- Copies already published under CC-BY-4.0 stay under it: the licence cannot be withdrawn, so the new terms bind only what is first published in studio.
- The SRD 5.2.1 attribution goes with the content; CC-BY-4.0 material may be carried in a work under narrower terms as long as the credit stays.
- Zoya's and Vera's agent files are copied to studio; Lev and Yan read studio as a second checkout; Dina's rules stay compiled into `nat20-devkit`.
- nat20-app's `ci/pull-goldens.sh` names this repository and `game/test/goldens/`, which CON-56 removes; it is repointed in that step whatever this decision says.

### Open, for Stas

1. The licence's name: CC BY-NC 4.0 (proposed), and not a share-alike or no-derivatives variant.
2. The tools in studio (the map generator, scripts): MIT like our other code (proposed), or non-commercial too.
3. Whether Fine Print will ever take money. If it may, studio's contribution terms must give the project the right to use a contribution commercially from the first outside PR; it cannot be added later without asking each author.

## Revisit when

The first outside writer is ready to start before CON-56 is: then the move goes first. Or, after the move, format changes need two PRs more than five times in four weeks: then option C is weighed again for the folders that keep changing.

## Sources

Proposal "Writers' repo (nat20-studio): proposal", Claude Doc https://claude.ai/artifact/V2ApYxEpCyaFzKKQvu6oEg; `tasks/rust-table/CON-56.md` (Stas's card of 2026-12-11); `NOTICE.md`; decisions 0011, 0018, 0043, 0116, 0124, 0125, 0126.
