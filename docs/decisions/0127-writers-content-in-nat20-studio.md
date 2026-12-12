# 0127. Writers' content moves to nat20-studio together with the map generator

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Stas, thread "Evaluate a writers' repo for world content", 2026-12-12 08:08Z, four answers to the proposal's questions: "Move the writers' content together with mapgen at CON-56"; "Zoya's read plus the green review enough"; "Yes, they move with the text"; "Do not allow commercial usage! But public yes." Claude recommended the first three. The licence's name and the three points under "Open, for Stas" are Claude's proposal and not yet his word. Accepted on merge.

## Context

Stas's card of 2026-12-11 already sends `tools/mapgen/` to a new repository, nat20-studio, at CON-56, as the home for the map generator, art and editors. The map generator reads `worlds/wend/map.json` and `margin-notes.json` and writes `worlds/wend/sheets/` and `chapter/`; moved alone, its input and its output stay in another repository.

Facts checked on `main` e3aa04d:

- From 2026-11-12 to 2026-12-12, 48 of 341 commits touched `scenarios/`, `worlds/`, `lore/` or `pregens/`, and 37 of those 48 changed code in the same commit. The content format still moves with the code.
- The Rust table reads content through path variables: `NAT20_REPO` (`nat20_table::pack::repo`), `NAT20_WORLDS_DIR`, `NAT20_PREGENS_DIR` and `NAT20_MAPS_DIR` (`nat20-api-server` `paths.rs`).
- About 18 crate files use the real Silent Mill, Fair in Wend and Wend as test fixtures.
- The storytelling bible is under `.claude/skills/zoya/references/`, a design path, so every change to it waits for Stas.
- The rules a writer must follow (the word list, the form of address, naming, the thesis, the length of a beat) and the story factory's format are in no repository.
- `NOTICE.md` publishes `pregens/`, `maps/`, `worlds/`, `scenarios/` and `lore/` under CC-BY-4.0, and this repository is public.
- nat20-app and the fork hold nothing a writer owns: the app has no pictures and pulls its words from this repository at a pinned commit; the fork's registry is rules data, mostly upstream's, read from one root.

The goal it serves is BUILD, "a stranger can build it": a writer should meet a repository of text and pictures, with no Rust and no contract rules.

## Options

### A. The content moves in the CON-56 step, with the map generator
- Pro: one move, one link pass, one new repository; the TS table is gone by then, so one table reads the content; the map generator keeps its input and output beside it.
- Con: a format change after the move is two PRs and a pin bump; an exit run's build becomes two commits.

### B. The content moves now
- Pro: writers get their repository at once.
- Con: it lands in the middle of the CON-55 cutover and the own-hero work, which both rewrite content paths; at last month's rate about 37 changes a month would each need two PRs; the frozen TS table would need a shim.

### C. The map generator moves alone; the content stays here for good
- Pro: no pin, no second checkout for the table.
- Con: the map generator reads and writes across repositories; a writer still meets a Rust workspace.

## Decision

A. At CON-56, `scenarios/`, `worlds/` (text, records and pictures together), `lore/`, the characters (`pregens/`, or `characters/` once decision 0116 is built) and the storytelling bible move to nat20-studio in the same step as `tools/mapgen/`, with their history.

- **How the table reads it:** a file `content.lock` in this repository names the studio commit the table was tested with; CI and `nat20-dev` check studio out at that commit; the server reads one content root. Studio's CI loads every pack with a released `nat20`. A git submodule and a download at build time were rejected: the first fails silently when nobody updates it, the second bakes content into the build.
- **The bible:** once outside `.claude/`, a change to it merges on Zoya's read and the 🟢 review, without Stas's label.
- **Pictures** move with the text: a place record and its picture change in one PR.
- **Licence:** studio is public and does not allow commercial use. Proposed name: CC BY-NC 4.0 for text and pictures.
- **What stays here:** `docs/design/`, `docs/decisions/`, `docs/scope/`, `contract/`, `tasks/`, the prompts' tool parts, and the test arena `maps/flat_arena.obj`. A new quest starts as a brief in studio; a design doc is written here only for what the scene, person and place files cannot say.
- **Before the move**, in this repository: a writers' page at the root and the bible's new place.

## Consequences

- CON-60 carries the move; CON-56 keeps the map generator's part and points at it.
- An exit run's build (decision 0043) is the table commit and the studio commit; `run.json` records both.
- Rule 7, the Layout table and `NOTICE.md` change in the PR that moves the content, not before.
- Copies already published under CC-BY-4.0 stay under it: the licence cannot be withdrawn, so the new terms bind only what is first published in studio.
- The SRD 5.2.1 attribution goes with the content; CC-BY-4.0 material may be carried in a work under narrower terms as long as the credit stays.
- Zoya's and Vera's agent files are copied to studio; Lev and Yan read studio as a second checkout; Dina's rules stay compiled into `nat20-devkit`.
- nat20-app's `ci/pull-goldens.sh` names this repository and `game/test/goldens/`, which CON-56 removes; it is repointed in that step whatever this decision says.

### Open, for Stas

1. The licence's name: CC BY-NC 4.0 (proposed), and not a share-alike or no-derivatives variant.
2. The tools in studio (the map generator, scripts): MIT like our other code (proposed), or non-commercial too.
3. Whether Fine Print will ever take money. If it may, studio's contribution terms must give the project the right to use a contribution commercially from the first outside PR; it cannot be added later without asking each author.

## Revisit when

A format change needs the two-PR dance more than five times in four weeks after the move, or the first outside writer is ready to start before CON-56 is: then the move goes first.

## Sources

Proposal "Writers' repo (nat20-studio): proposal", Claude Doc https://claude.ai/artifact/V2ApYxEpCyaFzKKQvu6oEg; `tasks/rust-table/CON-56.md` (Stas's card of 2026-12-11); `NOTICE.md`; decisions 0043, 0116, 0124, 0125.
