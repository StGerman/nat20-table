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

Done: the loop as one actor per game that owns its state and takes messages on a channel (design §5.3, inside as §7.4), `loop.ts`'s behaviour, the scripted seat, the Narrator, the players, describe and suggest in Rust; a parity harness runs both tables on the scripted fixtures, the seat tapes and CON-46's recordings and compares by design §7.2 (exit rows 1 and 2), in CI; and `nat20 new <adventure> [--lang] [--seat phone|ai]` starts a real game on the running server and prints its link and QR code (design §5.4).

## Status

todo. Design accepted in `docs/design/rust-table-design.md` §7.4 (Stas, 2026-12-11): each game a task on the server's runtime, its state behind a lock; the harness in three layers; 5 PRs after CON-53's last two (the price below, 6 PRs, stays Yan's until he prices this plan). No code before Stas's OK on it. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B8), decision 0118. Price: about 12,600 lines, 6 PRs, 13 to 18 thread-days, 6.5 h review.

2026-12-07 (CON-46): a recording answers a call by its body (sha256 of the body with object keys sorted), so a recording made before an edit of a prompt, a scene or a tool's description stops at the first call that edit changes. The harness records the fixtures it replays on the code it compares (one scene is about 3 min of model time and 18 MB raw; with the request bodies dropped for their keys and the `instructions` and `tools` the answers echo dropped, about 170 KB gzipped) and says how an edit refreshes them, or matches calls in a way that survives such an edit. CON-46's full baseline (nat20-runs `runs/full-2026-12-06T23-39-11-351Z`) replays on today's code only.
