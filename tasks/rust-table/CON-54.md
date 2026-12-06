---
type: Task
id: CON-54
title: "B8: the loop and the agents in Rust, and the parity harness"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: the loop as one actor task per game that owns its state and takes messages on a channel (design §5.3), `loop.ts`'s behaviour, the scripted seat, the Narrator, the players, describe and suggest in Rust; a parity harness runs both tables on the scripted fixtures, the seat tapes and CON-46's recordings and compares by design §7.2 (exit rows 1 and 2), in CI; and `nat20-table new <adventure> [--lang] [--seat phone|ai]` starts a real game on the running server and prints its link and QR code (design §5.4).

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B8), decision 0118. Price: about 12,600 lines, 6 PRs, 13 to 18 thread-days, 6.5 h review.
