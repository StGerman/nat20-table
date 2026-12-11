---
type: Task
id: CON-50
title: "B4: the Rust Responses session with its relay, direct and fake transports"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: request bodies composed as `game/src/agents/responses/` composes them (whole history, `store: false`, streamed, function tools), the SSE reader, the tool loop, and the relay, direct and fake transports; every request equal to the TS table's on CON-46's recordings by design §7.2 (values, strings exact).

## Status

partial: the session, the stream reader and the relay, fake, record and replay transports are in `nat20_table::responses`, held to the TS session by `game/test/responses-parity.test.ts` on a synthetic recording made fresh each run (PR 1); bodies go out with their keys sorted on both tables. Open: the direct transport and `xtask responses-oracle` (PR 2). Design §7.3 (accepted by Stas 2026-12-11, table #668). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B4), decision 0118. Price: about 1,800 lines, 1 to 2 PRs, 2.5 to 3.5 thread-days, 0.9 h review.
