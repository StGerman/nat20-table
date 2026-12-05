---
type: Task
id: CON-43
title: "The app speaks the seat wire: the Seat module"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #15 §3, §4.1, §5.1 (PR 2). In StGerman/nat20-app. After CON-42.

Done means:
- `Packages/TableKit/Sources/Seat/`: `SeatMessage`, `TableEvent`, `Prompt`, `Intent` as hand-written `Codable`, decoding only the fields the reducer reads; an unknown kind is `.unknown`; `Tape` reads and writes the tape format.
- `SeatClient`, an actor on `URLSessionWebSocketTask`: reads `hello` and its `seq` mark, sends `resume` from the last applied `seq`, reconnects after 1, 2, 4, then every 5 s while in front, stops on close 4001; sends only `intent` and `resume`.
- `Wire.generated.swift` from the table's `wire.json`, never by hand.

Check: every recorded message of every tape decodes; an unknown kind is skipped; a known kind with a broken body is a fault; `SeatClient` against a local WebSocket fake (resume, backoff, 4001): test, no model (SwiftPM).

## Status

done. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design).
Landed in nat20-app #16 (2026-12-04): `Packages/TableKit/Sources/Seat/` with a one-pass `JSONParser` (Foundation's decoder took 2.5 s on the 2,076 tape messages, this one 0.5 s on Linux debug), decoding that checks the fields the reducer reads, a player-view engine roll included (a broken one is a fault with its `seq`, nat20-app #17); `SeatClient` reuses Relay's `RelaySocket`/`WebSocketConnection` (a `URLSessionWebSocketTask`) rather than a second socket type; the app starts and stops it with the screen, so "while in front" lands with the app frame (CON-28). `ci/pull-goldens.sh` writes `Wire.generated.swift`. 21 tests, also on Linux.
