---
type: Task
id: MAP-40
title: "The party's map in the app: a baked base, the overlay the seat holds, and «Карта» on the page"
pri: P2
dest: Ours
size: L
state: todo
area: "7. Maps and scenario (E7)"
---

Design `docs/design/party-map-design.md` (accepted in part: Stas merged it, table #533, and answered its §10 on 2026-11-28), decision 0106 (Proposed until the client is picked); builds on decision 0104 (the margin notes). Stas, card «Сейчас: дизайн», 2026-11-28: "write MAP-40 and a short design: where the map sits in the app, its layers, its data; for my review before any code".

The gap: the party's map lives only in the project files (`worlds/wend/mapgen/`), drawn as one picture per state; no view carries the margin notes, and no seat shows the map.

Done means, in the design's §11 order:
- PR 1, 0104's contract: `worlds/wend/margin-notes.json` read by the engine; a party seat's `world.notes` carries the notes that show (id, hand, lines, `struck`), never `when` or `check`; the DM's view carries all; `protocol.md` rows, a fixture, the visibility scan's two cases, 0104's `pack check` rules.
- PR 2, the sheets and their generator: the generator moves to `tools/mapgen/` with its inputs (the relief and the height grid) and `npm run map:bake`, and a bake from the checkout puts every note and name where the frozen layouts say and matches the project files' sheets by eye (Stas, 2026-11-28: «Генератор сохраняем в repo»); `worlds/wend/sheets/` holds two bases with no sign, no lettering, no note, no drawing and no road to a place that can be undiscovered (≤450 KB each), `layout.json` with a words hash, `names.json`, drawings (≤150 KB each); Caveat and Bad Script in `game/src/page/fonts/` with their `OFL.txt` (≤150 KB both), only after Stas has accepted them in the design guide «Fine Print» (design §10.6). The coast study stays in the project files.
- PR 3, the seat's map: `SeatMap` built from the seat's player world view, `layout.json` and the scene's place record; sent when a narrated part reaches the seat and on attach, holding only lines whose deed's event the seat has been told (the told-through mark), on attach too; the party's mark on a road measured from `came_from`; `fresh` lines; drawings only through a route gated on the seat's last map; nothing stored.
- PR 4, the page: «Карта» beside «Люди» («Лист» goes to the hero's portrait, Stas 2026-11-28), and the third swipe page after «Где все» with three dots (Stas, 2026-11-28: «Я хочу и свайп и кнопке»), open the map on the phone and the Mac, on the sheet with the party's mark; a drag pans the sheet, and the pager takes a swipe only at the sheet's left edge or from the screen's edge; pinch and pan; the sheet switch; the legend in both hands; a dot and one story line with «Показать» for a new company line; the strike drawn in once; Reduce Motion; paper dimmed under dark.

Check (each row names its lowest layer, decision 0080):
1. Rule 3 on the seat's map and the drawing route: test, no model.
2. The bases carry nothing that can be hidden: test, no model; Zoya looks once: a person.
3. A company line never reaches the seat before the narration that covers its deed's event (The Way Back's bridge, Mill s3 both endings with the fight's end held for `combat_over`, a reattach between deed and narration): test, no model (seat-wire replay).
4. Every id has a position on its sheet in both languages and the layout is fresh: test, no model (`pack:check`).
5. The page's button, the swipe on from «Где все» and back at the edge, views, gestures, legend, dot, «Показать», Reduce Motion and dark: test, no model (Playwright WebKit).
6. The bridge stack reads at the opening zoom on Stas's iPhone: a person.
7. The Narrator tells the outcome before its line appears: a live run smaller than an exit run (inside AGT-160).
8. Vera reads the design's §6.3 lines and a screenshot of the bridge: a person.

## Status

todo. Written 2026-11-28 with the design. Stas answered its §10 the same evening: the swipe and the button, the hands through the design guide first, the generator in the repo, and MAP-40 in this milestone. Waits on: the dark theme (§10.5) and the first client (§10.9); PR 4 waits on the client, PRs 1 to 3 do not. `pri` and `size` are placeholders for Yan. Zoya's board check and Vera's two reads are quoted in the design's §12.
