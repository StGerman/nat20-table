---
type: Task
id: CON-50
title: "B4: the Rust Responses session with its relay, direct and fake transports"
pri: P1
dest: Ours
size: L
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: request bodies composed as `game/src/agents/responses/` composes them (whole history, `store: false`, streamed, function tools), the SSE reader, the tool loop, and the relay, direct and fake transports; every request equal to the TS table's on CON-46's recordings by design §7.2 (values, strings exact).

## Status

done: `nat20_table::responses` holds the session, the stream reader and the relay, direct, fake, record and replay transports (design §7.3, accepted by Stas 2026-12-11, table #668). `game/test/responses-parity.test.ts` holds the Rust session to the TS one on a synthetic recording made fresh each run, body text included, and runs `xtask responses-oracle` on it. On CON-46's baseline (603 calls, 30 agent chains) the oracle finds every body Rust posts in the recording (table #683). The loop picks a transport in CON-54. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B4), decision 0118.
