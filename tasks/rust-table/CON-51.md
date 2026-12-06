---
type: Task
id: CON-51
title: "B5: tracing to Langfuse and prompts pull and push in Rust"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: the spans `game/src/tracing.ts` sends today (roles, usage, cached tokens) sent over OTLP to Langfuse from Rust, env-only as today (`LANGFUSE_*` in `.env`); `prompts pull` and `prompts push` as `cargo xtask prompts`.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B5), decision 0118. Price: about 1,050 lines, 1.5 to 2 thread-days, 0.5 h review.
