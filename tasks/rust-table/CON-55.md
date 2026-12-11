---
type: Task
id: CON-55
title: "B9: the dev harness in xtask, and the cutover"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `nat20-dev play|runs|audit|check|seat` (crate nat20-devkit, Stas's card 2026-12-11; was `cargo xtask play|bench|runs|audit`) doing what `npm run play:*`, `runs:upload`, `audit:*` and Dina's narration check do, with no card bench (F22 dropped) and the run report cut to its p95 numbers (N14 narrowed), plus `nat20-dev seat <id>`, a seat that prints raw events and takes typed moves; the Rust table the default on every play command; exit rows 4 and 5 played on one build; CLAUDE.md's Commands, Layout and Architecture sections changed ("one engine process per game session" becomes "one game per table process"). Ends the freeze.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B9), decision 0118. Price: about 8,600 lines, 4 PRs, 6 to 8 thread-days, 4.3 h review; one full run and about 0.75 h of Stas at the table.

2026-12-11: the dev harness moves from xtask to crate nat20-devkit and loses the bench and the verdicts (Stas's decisions in the deletion audit; see CON-56's Status).
