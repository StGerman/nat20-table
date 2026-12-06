---
type: Task
id: CON-49
title: "B3: the Rust seat server, relay hub, QR code, and tables from the terminal"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: the seat wire and the relay wire served from Rust by one `axum` server that routes by table id (`/table/{id}/seat`, `/table/{id}/relay`) to each game's actor through a registry of senders (design §5.3), so one process can host several tables, with today's guards (the link's token, the home-network check, a dropped relay resends its calls, a locked phone waits); the `fineprint://` link built there and printed as a QR code (crate `qrcode`, half blocks, explicit colours, four-module quiet zone, decoded back with `rqrr` in a test); the command line of design §5.4, the binary `nat20` in its own crate `crates/nat20-cli` (`clap`): `nat20 serve`, `ls`, `qr <id>`, `stop <id>` and `new --replay <seat-wire.jsonl>`, which plays a recorded tape to the phone with no model, over loopback-only `/admin` routes with the token file `~/.nat20/server.json` (mode 0600). Checked against nat20-app's client and the recorded tapes. Freezes `game/src/seat-wire/` and `game/src/relay-wire/` (milestone Freeze).

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B3), decision 0118. Price: about 2,400 lines, 2 PRs, 3 to 4 thread-days, 1.2 h review.
