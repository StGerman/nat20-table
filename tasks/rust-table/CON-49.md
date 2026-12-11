---
type: Task
id: CON-49
title: "B3: the Rust seat server, relay hub, QR code, and tables from the terminal"
pri: P1
dest: Ours
size: L
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: the seat wire and the relay wire served from Rust by one `axum` server that routes by table id (`/table/{id}/seat`, `/table/{id}/relay`) to each game's actor through a registry of senders (design §5.3), so one process can host several tables, with today's guards (the link's token, the home-network check, a dropped relay resends its calls, a locked phone waits); the `fineprint://` link built there and printed as a QR code (crate `qrcode`, half blocks, explicit colours, four-module quiet zone, decoded back with `rqrr` in a test); the command line of design §5.4, the binary `nat20` in its own crate `crates/nat20-cli` (`clap`): `nat20 serve`, `ls`, `qr <id>`, `stop <id>` and `new --replay <seat-wire.jsonl>`, which plays a recorded tape to the phone with no model, over loopback-only `/admin` routes with the token file `~/.nat20/server.json` (mode 0600). Checked against nat20-app's client and the recorded tapes. Freezes `game/src/seat-wire/` and `game/src/relay-wire/` (milestone Freeze).

## Status

done 2026-12-11. The last part (table PR on top of CON-48): `GET /table/{id}/art/<path>` (`crates/nat20-table/src/art.rs`), gated as TS `seat-wire/art.ts` is on the typed situation (place picture, plans, chapter drawing, faces by handle and kind, map sheets and pieces), the token in a header only, ETag and 304, `nat20 serve --repo` for where the pictures lie (this checkout by default); and the seat actor writes `seat-wire.jsonl` when its config names one (`SeatConfig::tape`), checked by playing all 7 golden tapes and reading each back equal. The live table that gives it a run folder is CON-54's. The app's side landed in app #55 (the link's `table`, every path under `/table/{id}/`, `/art/` included).

partial 2026-12-07 (Stas asked for the session part in pure Rust first, ahead of CON-48). Landed: `crates/nat20-seat-contract` (seat, relay and `/admin` messages; a seat event's and a prompt's body untyped until CON-48; hashes still the TS table's, read from `game/test/goldens/wire.json`); `crates/nat20-table` (one `axum` server, the registry of tables by id, the seat actor with its resume log, the relay hub actor, the replay, the link with `table=<id>`, the QR code decoded back with `rqrr`); `crates/nat20-cli` (`nat20 serve | new --replay | ls | qr | stop`, `~/.nat20/server.json` 0600); fixture `contract/seat/replay.jsonl`. Owed: `/table/{id}/art/` (needs CON-48's typed events for its gate), the run folder's `seat-wire.jsonl` from a Rust table, and the app's side (link `table`, paths `/table/{id}/…`: an `app:` PR). The TS seat wire and relay wire are frozen from this merge (milestone Freeze). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B3), decision 0118. Price: about 2,400 lines, 2 PRs, 3 to 4 thread-days, 1.2 h review.
