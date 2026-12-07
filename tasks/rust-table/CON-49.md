---
type: Task
id: CON-49
title: "B3: the Rust seat server, relay hub, QR code, and tables from the terminal"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: the seat wire and the relay wire served from Rust by one `axum` server that routes by table id (`/table/{id}/seat`, `/table/{id}/relay`) to each game's actor through a registry of senders (design §5.3), so one process can host several tables, with today's guards (the link's token, the home-network check, a dropped relay resends its calls, a locked phone waits); the `fineprint://` link built there and printed as a QR code (crate `qrcode`, half blocks, explicit colours, four-module quiet zone, decoded back with `rqrr` in a test); the command line of design §5.4, the binary `nat20` in its own crate `crates/nat20-cli` (`clap`): `nat20 serve`, `ls`, `qr <id>`, `stop <id>` and `new --replay <seat-wire.jsonl>`, which plays a recorded tape to the phone with no model, over loopback-only `/admin` routes with the token file `~/.nat20/server.json` (mode 0600). Checked against nat20-app's client and the recorded tapes. Freezes `game/src/seat-wire/` and `game/src/relay-wire/` (milestone Freeze).

## Status

partial 2026-12-07 (Stas asked for the session part in pure Rust first, ahead of CON-48). Landed: `crates/nat20-seat-contract` (seat, relay and `/admin` messages; a seat event's and a prompt's body untyped until CON-48; hashes still the TS table's, read from `game/test/goldens/wire.json`); `crates/nat20-table` (one `axum` server, the registry of tables by id, the seat actor with its resume log, the relay hub actor, the replay, the link with `table=<id>`, the QR code decoded back with `rqrr`); `crates/nat20-cli` (`nat20 serve | new --replay | ls | qr | stop`, `~/.nat20/server.json` 0600); fixture `contract/seat/replay.jsonl`. Owed: `/table/{id}/art/` (needs CON-48's typed events for its gate), the run folder's `seat-wire.jsonl` from a Rust table, and the app's side (link `table`, paths `/table/{id}/…`: an `app:` PR). The TS seat wire and relay wire are frozen from this merge (milestone Freeze). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B3), decision 0118. Price: about 2,400 lines, 2 PRs, 3 to 4 thread-days, 1.2 h review.
