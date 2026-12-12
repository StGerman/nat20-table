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

Done, as decision 0127: `tools/mapgen/`, `scenarios/`, `worlds/` (pictures included), `lore/`, the characters and the storytelling bible live in the repository nat20-studio with their history; this repository names the studio commit it was tested with in `content.lock`, CI and `nat20-dev` check it out, and one content root gives the server its worlds, its characters and its packs; a command loads a pack with no model and reports its refusals, a build of it is released, and studio's CI runs it on every pack; `run.json` records the studio commit beside the table's, and a run is clean only at the commit in `content.lock`; the paths in CLAUDE.md, `README.md`, `NOTICE.md`, `.github/`, the live docs, the open tasks and the agent files point at the new place, while `docs/tasks-done.md`, closed tasks and accepted decision records stay as written; the licence line is changed by the rule in decision 0127, nat20-app's Credits screen included; Zoya's and Vera's agent files are in studio. Lowest layer: a test with no model (the suite green against the pinned studio commit; studio's CI loads the three packs); then an all-AI *Silent Mill* on that pair of commits.

## Status

todo. One step with the map generator's move; CON-56 closes after it. The characters move as `pregens/` if decision 0116 is not built by then. Before it, in this repository and in their own PRs: a writers' page at the root, and the bible out of `.claude/`. The repository is Stas's to create, or a thread's as a private one on his word; it goes public once the three points open in decision 0127 are answered: the licence's name, the tools' licence, the contribution terms. Size is a first guess, for Yan to price. Written 2026-12-12.
