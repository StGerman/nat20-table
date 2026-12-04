---
type: Task
id: CON-43
title: "The app speaks the seat wire: the Seat module"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #15 §3, §4.1, §5.1 (PR 2). In StGerman/nat20-app. After CON-42.

Done means:
- `Packages/TableKit/Sources/Seat/`: `SeatMessage`, `TableEvent`, `Prompt`, `Intent` as hand-written `Codable`, decoding only the fields the reducer reads; an unknown kind is `.unknown`; `Tape` reads and writes the tape format.
- `SeatClient`, an actor on `URLSessionWebSocketTask`: reads `hello` and its `seq` mark, sends `resume` from the last applied `seq`, reconnects after 1, 2, 4, then every 5 s while in front, stops on close 4001; sends only `intent` and `resume`.
- `Wire.generated.swift` from the table's `wire.json`, never by hand.

Check: every recorded message of every tape decodes; an unknown kind is skipped; a known kind with a broken body is a fault; `SeatClient` against a local WebSocket fake (resume, backoff, 4001): test, no model (SwiftPM).

## Status

todo. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design).
