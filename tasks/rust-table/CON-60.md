---
type: Task
id: CON-60
title: "Writers' content moves to nat20-studio with the map generator"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done, as decision 0127: `tools/mapgen/`, `scenarios/`, `worlds/` (pictures included), `lore/`, the characters, the portraits the table serves, and the storytelling bible live in the repository nat20-studio with their history; this repository names the studio commit it was tested with in `content.lock`, CI and `nat20-dev` check it out, and the table and the engine find worlds, characters, packs and pictures under one content root; studio's CI loads every pack with no model and reports its refusals; `run.json` records the studio commit beside the table's, and a run is clean only at the commit in `content.lock`; the paths in CLAUDE.md, `README.md`, `NOTICE.md`, `.github/`, the live docs, the open tasks and the agent files point at the new place, while `docs/tasks-done.md`, closed tasks and accepted decision records stay as written; the licence line is changed by the rule in decision 0127, nat20-app's Credits screen included; Zoya's and Vera's agent files are in studio. Lowest layer: a test with no model (the suite green against the pinned studio commit; studio's CI loads the three packs); then an all-AI *Silent Mill* on that pair of commits.

## Status

todo. One step with the map generator's move, after CON-56's PR that removes `game/`; CON-56 closes after it. First a short design in its own PR, as decision 0127 asks: which lookups the content root replaces, how studio's CI loads a pack, and the order of a format change across two repositories. The characters move as `pregens/` if decision 0116 is not built by then. Before it, in this repository and in their own PRs: a writers' page at the root (done, table #724: `WRITING.md` and `STYLE.md`), and the bible out of `.claude/` (done, table #732: `bible/`). The repository is Stas's to create, or a thread's as a private one on his word; decision 0136 answers the three points decision 0127 left open, so it may be public from the start: content under CC BY-NC 4.0, the tools' code under MIT with the fonts left under OFL 1.1, and contribution terms that give the project a commercial right, written into studio's licence files, `CONTRIBUTING.md` and pull request template in this task, with the new line in CLAUDE.md Rule 7's list of sources. Size is a first guess, for Yan to price. Written 2026-12-12.

Design 2026-12-17: `docs/design/studio-content-root-design.md` answers 0127's three questions (the root `studio_root()` and `$NAT20_STUDIO`; studio's CI builds `nat20-dev` from table `main` and runs a new `pack load`, the pack check goes; a format change lands additive first, then studio, then the `content.lock` bump) and lists the PRs in order.

PR 2 of the design's §8 (2026-12-18): the content root `paths::studio_root()` (`$NAT20_STUDIO`, else `studio/` once `content.lock` exists, else the checkout), every pack, world, character and portrait lookup through it, and the contract fixtures' own characters in `contract/fixtures/characters/`. No behaviour change while `content.lock` does not exist (table #820). nat20-studio exists (public, empty, 2026-12-18).

PR 3 (2026-12-18): `nat20-dev pack load` replaces `pack check`: the table's reader, the files the records name (portraits, place pictures and plans, the place rules) and the engine loading every scene, the campaign and the stat blocks; `pack/check.rs`, `pack/text_scene_check.rs`, the pack check's test and the card, goods and roster checks it was the last reader of are gone. Left under CON-60: the world crate's deck validation mark (`nat20-world` `deck.rs`), which runs at engine load and is its own change.
