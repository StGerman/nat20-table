---
type: Task
id: CON-75
title: "The TLS link"
pri: P1
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.3: `table_link` adds `&tls=1` under `--public-host <name>`, port 443; a link without it still means `ws://`.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-c) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit rows 1 and 4 (the server half). Builds on the Rust table after the cutover (CON-55, CON-56).
