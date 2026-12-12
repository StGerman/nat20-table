---
type: Task
id: CON-60
title: "Writers' content moves to nat20-studio with the map generator"
pri: P2
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done, as decision 0127: `scenarios/`, `worlds/` (pictures included), `lore/`, the characters and the storytelling bible live in the repository nat20-studio with their history; this repository names the studio commit it was tested with in `content.lock`, CI and `nat20-dev` check it out, and the server reads one content root; studio's CI loads every pack with a released `nat20`; `run.json` records the studio commit beside the table's; CLAUDE.md (Layout, Rule 7), `NOTICE.md` and the links in `docs/`, `tasks/` and `.claude/` point at the new place; Zoya's and Vera's agent files are in studio. Lowest layer: a test with no model (the suite green against the pinned studio commit; studio's CI loads the three packs); then an all-AI *Silent Mill* on that pair of commits.

## Status

todo. Runs in the CON-56 step, with `tools/mapgen/`; waits for the characters format of decision 0116 to be on `main`. Before it, in this repository and in their own PRs: a writers' page at the root, and the bible out of `.claude/`. The repository is Stas's to create and to make public. Open with Stas (decision 0127): the licence's name, the tools' licence, the contribution terms. Written 2026-12-12.
