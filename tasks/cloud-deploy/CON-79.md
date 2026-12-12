---
type: Task
id: CON-79
title: "nat20-app: `wss://` for a TLS link"
pri: P1
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.3, in StGerman/nat20-app: `TableLink` builds `wss://` (and `https://` for `/art/`) when the link has `tls=1`, `ws://` otherwise; `NSAllowsLocalNetworking` stays for the home network.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-f) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit row 4. Builds on the Rust table after the cutover (CON-55, CON-56).
