---
type: Task
id: CON-52
title: "B6: packs, text scenes and pack check in Rust"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `game/src/pack/` in Rust (packs, text scenes, place records and pick, campaign, chapter drawing); `cargo xtask pack check|places|schema` gives the same results as `npm run pack:*` on every pack on main. Freezes `game/src/pack/`.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B6), decision 0118. Price: about 4,200 lines, 2 PRs, 3 to 4 thread-days, 2.1 h review.
