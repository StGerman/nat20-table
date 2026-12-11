---
type: Task
id: CON-50
title: "B4: the Rust Responses session with its relay, direct and fake transports"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: request bodies composed as `game/src/agents/responses/` composes them (whole history, `store: false`, streamed, function tools), the SSE reader, the tool loop, and the relay, direct and fake transports; every request equal to the TS table's on CON-46's recordings by design §7.2 (strings exact, tool-schema key order kept).

## Status

todo; its design is §7.3 (Proposed 2026-12-11, table #668). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B4), decision 0118. Price: about 1,800 lines, 1 to 2 PRs, 2.5 to 3.5 thread-days, 0.9 h review.
