---
type: Task
id: CON-51
title: "B5: tracing to Langfuse and prompts pull and push in Rust"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: the spans `game/src/tracing.ts` sends today (roles, usage, cached tokens) sent over OTLP to Langfuse from Rust, env-only as today (`LANGFUSE_*` in `.env`); `prompts pull` and `prompts push` as `cargo xtask prompts`.

## Status

done 2026-12-11. PR 1: `nat20_table::prompts` reads the prompt files and their parts as `game/src/agents/prompts.ts` does, or a Langfuse label's versions (`PROMPTS=langfuse:<label>`), checked against each prompt's shape; `nat20_table::langfuse` reads the keys from the shell or `.env`; `cargo run -p xtask -- prompts pull|push [--label]` does what `npm run prompts:pull|push` does; every HTTP client starts from `nat20_table::http::builder()` (rustls with `ring` and the system's roots; `deny.toml` checks only the targets we build, since `rustls-platform-verifier` reaches the CDLA `webpki-root-certs` on wasm32 alone). `game/test/prompts-parity.test.ts` holds the parts against the TS reading. PR 2: `nat20_table::tracing` sends each turn as one Langfuse trace over OTLP/HTTP JSON (an agent span, a generation per API call linking its role's prompt version, a tool span per tool call), from a tokio task a session hands turns to and never waits on, with the TS exporter's span names, times, attributes and Langfuse headers; `nat20_table::usage` holds the turn record of `usage.jsonl` and its price. `game/test/tracing-parity.test.ts` sends the same turns through both tracers to a stand-in Langfuse and holds every span against the TS exporter's own POST (`cargo run -p xtask -- trace send`). Sessions start calling it in CON-50 (they never did: CON-128). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B5), decision 0118. Price: about 1,050 lines, 1.5 to 2 thread-days, 0.5 h review.
