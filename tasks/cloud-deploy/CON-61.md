---
type: Task
id: CON-61
title: "The idle limit"
pri: P1
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.5: `--idle-limit 30m`; a table with neither seat nor relay connected for 30 continuous minutes ends as an operator stop; any reconnect resets the clock; a held model call is cancelled with the table and recorded as aborted. Home `nat20 serve` keeps no limit.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-b) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit row 3 (the idle half). Builds on the Rust table after the cutover (CON-55, CON-56).
