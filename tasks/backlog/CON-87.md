---
type: Task
id: CON-87
title: "The app writes its own sentences from the seat's events"
pri: P2
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Today the table writes every sentence the phone shows, in the run's language, and the app shows the event's `text` (nat20-app `Shown.swift`). Audit row N22, dropped: the app words the events itself, from their data (names, rolls, coins, the refusal's kind), in English and, through the app's String Catalog, in Russian; the table sends data, not sentences. Stas's decision in the deletion audit of 2026-12-11 ("Code to delete after CON-56", Claude Doc https://claude.ai/artifact/4SdwRBieRBP462wYjt3vCU), its own task since his answer of 2026-12-14.

Done: the app words every seat event kind it shows from its fields, with its own tests on the frozen goldens (`contract/seat/goldens/`); then the table drops what only those sentences need, each place marked `DEPRECATED(CON-87)`: `seat_line` and the Russian words in `seat_lines.rs` (after `SeatNames`, `PeopleBook`, `event_line`, `your_line` and `coin_phrase` move out), `guide.rs`, the worded refusals in `seat_data.rs` (sent as their kind instead), `format_sheet` in `view.rs` (the app draws the sheet), the sentence helpers, move menu and panel labels in `words.rs` with its Russian-only words (F08), the Russian views in `seat_views.rs`, and the seat's Russian dictionary `ru/options.json`. A refusal's kind on the wire is a seat contract change (Rule 1). Order: the app first, since an installed app that still reads `text` would show nothing.

## Status

todo. Was part of CON-56 (its PR 3d).
