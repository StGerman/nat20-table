---
type: Task
id: CON-30
title: "Who's where in the app, over the place's painted plan"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §7.3, #14 §5.7 P2 (PR 6). In StGerman/nat20-app, with one `table:` part. Needs MAP-39's client half and CON-28.

Done means:
- `table:` plan records gain `frame_ft`, the rectangle in feet the painted plan covers, and `SeatPlace` gains `plan_frame_ft?`, sent only with `plan`, with its line in the visibility table.
- The page shows the place's painted plan for the time and theme, scaled to cover and centred on the party, else the table's layout; 40 pt tokens with rings, "you" on the player; labels placed by the reducer's ported rule; names hidden until the narration names the person.
- On the player's turn the reach ring with "You can get here this turn"; moving stays a move in the dock.
- Drag pans, pinch zooms, and a drag past the plan's edge hands over to the pager. On the road: the leg and the watch, and a way to Map.

Check: the plan by time and theme, the fallback layout, the reach ring, names after their narration, the hand-over at the edge, the road: test, no model (SwiftPM on tapes, UI tests). `plan_frame_ft` only with `plan`: test, no model (the visibility scan). Tour pictures: a person (Stas).

The page's dots and one-time hint (2026-11-24) are gone: the bar of four replaced them (nat20-app #13, Stas 2026-12-04).

## Status

todo. Written 2026-11-28 from `docs/design/registries-and-picture-book-design.md` §11. Rewritten 2026-12-04 for the native app after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design): the page is frozen (decision 0113), and this row is built in StGerman/nat20-app.

2026-12-05, UI sweep (Stas: «Зачистим сразу все что устарело»): partial. Built on both sides: tokens, names, the reach ring and the road in nat20-app #22; the painted plan under the tokens from `plan_art` and `plan_frame_ft` (table `game/src/pack/place-pick.ts`, app `Screen/Yard.swift`). Open: Stas's look at the yard on his phone (the plan was fitted by hand, up to about 4 ft off); then done.
