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

Done: `cargo xtask play|bench|runs|audit` doing what `npm run play:*`, `runs:*` and `audit:*` do; the Rust table the default on every play command; exit rows 4 and 5 played on one build; CLAUDE.md's Commands, Layout and Architecture sections changed ("one engine process per game session" becomes "one game per table process"). Ends the freeze.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B9), decision 0118. Price: about 8,600 lines, 4 PRs, 6 to 8 thread-days, 4.3 h review; one full run and about 0.75 h of Stas at the table.
