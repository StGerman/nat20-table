---
type: Task
id: MAP-40
title: "The party's map in the app: a baked base, baked pieces the seat names, and «Карта» in the native client"
pri: P2
dest: Ours
size: L
state: partial
area: "7. Maps and scenario (E7)"
---

Design `docs/design/party-map-design.md` (accepted: Stas merged it, table #533, and answered its §10 on 2026-11-28 and 2026-12-03), decision 0106 (Accepted 2026-12-03); builds on decision 0104 (the margin notes). Stas, card «Сейчас: дизайн», 2026-11-28: "write MAP-40 and a short design: where the map sits in the app, its layers, its data; for my review before any code".

The gap: the party's map lives only in the project files (`worlds/wend/mapgen/`), drawn as one picture per state; no view carries the margin notes, and no seat shows the map.

Done means, in the design's §11 order:
- PR 1, 0104's contract: `worlds/wend/margin-notes.json` read by the engine; a party seat's `world.notes` carries the notes that show (id, hand, lines, `struck`), never `when` or `check`; the DM's view carries all; `protocol.md` rows, a fixture, the visibility scan's two cases, 0104's `pack check` rules.
- PR 2, the sheets and their generator: the generator moves to `tools/mapgen/` with its inputs (the relief and the height grid) and `npm run map:bake`, and a bake from the checkout puts every note and name where the frozen layouts say and matches the project files' sheets by eye (Stas, 2026-11-28: «Генератор сохраняем в repo»); `worlds/wend/sheets/` holds four bases, the two sheets light and dark (Stas, 2026-12-03: «Темный лист»), with no sign, no lettering, no note, no drawing and no road to a place that can be undiscovered (≤450 KB each), the pieces per language and theme (each sign, name, later road, note line, strike and drawing's caption, cut to its box; design §10.10), `layout.json` with every piece's place and a words hash, `names.json`, drawings per theme (≤150 KB each); in the dark bake the two hands keep two colours (design §6.2); Caveat and Bad Script in `tools/mapgen/fonts/` with their `OFL.txt`, for the bake only (the app ships none). The coast study stays in the project files.
- PR 3, the seat's map: `SeatMap` built from the seat's player world view, `layout.json` and the scene's place record; sent when a narrated part reaches the seat and on attach, holding only lines whose deed's event the seat has been told (the told-through mark), on attach too; the party's mark on a road measured from `came_from`; `fresh` lines; pieces and drawings only through a route gated on the seat's last map; each piece with its words as a VoiceOver label; nothing stored.
- PR 4, nat20-app, native SwiftUI (Stas, 2026-12-03, design §10.9), the app's PR 8 (nat20-app #13 §7.4, #15): «Карта» in the bottom bar of four and the third swipe page after «Где все» (Stas, 2026-11-28: «Я хочу и свайп и кнопке»; the dots gave way to the bar on 2026-12-04), open the map on the phone and the Mac, on the sheet with the party's mark; the baked pieces shown by id over the base (Stas, 2026-12-03: «Печь кусочки», design §10.10); `SeatMap` as hand-written Swift types in the app's `Seat` module and its part of the screen in `Screen`, Swift only (decision 0113); a drag pans the sheet, and the pager takes a swipe only at the sheet's left edge or from the screen's edge; pinch and pan; the sheet switch; the legend in both hands, open the first time the map is opened in a game and folded into a "Legend" button after (Stas, 2026-12-04, amends the design's §6.1); a dot on Map from the start of a game until it is first opened; a dot and one story line with «Показать» for a new company line; the strike drawn in once; Reduce Motion; the dark sheet under dark.

Check (each row names its lowest layer, decision 0080):
1. Rule 3 on the seat's map and the route for pieces and drawings: test, no model.
2. The bases carry nothing that can be hidden: test, no model; Zoya looks once: a person.
3. A company line never reaches the seat before the narration that covers its deed's event (The Way Back's bridge, Mill s3 both endings with the fight's end held for `combat_over`, a reattach between deed and narration): test, no model (seat-wire replay).
4. Every id has a position on its sheet in both languages and the layout is fresh: test, no model (`pack:check`).
5. The client's button, the swipe on from «Где все» and back at the edge, views, gestures, legend, dot, «Показать», Reduce Motion and dark: test, no model (XCTest UI tests on the iOS simulator).
6. The bridge stack reads at the opening zoom on Stas's iPhone: a person. The crop passed on 2026-12-03 (Stas: «Да»); read again in the client.
7. The Narrator tells the outcome before its line appears: a live run smaller than an exit run (inside AGT-160).
8. Vera reads the design's §6.3 lines and a screenshot of the bridge: a person.

## Status

partial. 2026-12-04, PR 1 (Stas, card «Сразу MAP-40 целиком»): `worlds/wend/margin-notes.json` holds the Dead Man's notes and drawings and the company's lines from the project files, `fire_ring` cut until a Highsteads scene shows the ring (0104's content owed). The engine reads it for a campaign and for a site session alike, so the one-shot Mill shows its notes too; the notes sit at the state's top level (`notes`), not inside `world`, because a site session has no world view. The DM's state lists every note with its trigger and `shows`; a player's lists the notes that show, with `id`, `hand`, `sheet`, `drawing`, `lines` and `struck` only. Fixture `margin_notes.jsonl`; the visibility scan refuses `when`, `show`, `over`, `shows` and `check` in a player view and checks that no company line shows before its deed; `tests/deeds.rs` checks that every line's deed is written on its world and that lines over one note wait on deeds written one at a time. Not checked: a stranger note at an undiscovered place, since a note names no place (layout lives in PR 2's `layout.json`).

2026-12-04, PR 2 part 1, the move: `tools/mapgen/` holds the bake's code (`working.ts`, `notes.ts`, `glyphs.ts`, `project.ts`, `lib.ts`, `views.json`), its inputs (the relief and the height grid in `input/`, the cleaned drawings in `input/drawings/`), the frozen layouts in `layouts/`, and Bad Script, Caveat and Literata with their `OFL.txt`; the names moved to `worlds/wend/sheets/names.json`. `npm run map:bake` reads the engine's `worlds/wend/margin-notes.json` and remakes the ten sheets in about 40 s: six match the project files' to the pixel, and the other four differ only where `fire_ring` was cut and by a hair on two strikes. The image-model tools, `area.ts`, `region.ts`, `control.ts` and `paint.ts` stay in the project files: the bake doesn't use them. Part 2, the bases, pieces, dark theme and `layout.json`, follows.

Earlier: todo. Written 2026-11-28 with the design. Stas answered its §10 the same evening: the swipe and the button, the hands through the design guide first, the generator in the repo, and MAP-40 in this milestone. On 2026-12-03 Stas picked native SwiftUI as the client (§10.9), passed the bridge crop, and gave Lucide `map` to «Карта». The same night he chose baked pieces (§10.10) and a dark sheet (§10.5), and 0106 was accepted. He also took `land-plot` for «Где все» (§10.11), which is the client's work, not MAP-40's. Nothing waits on Stas before PR 1. `pri` and `size` are placeholders for Yan. Zoya's board check and Vera's two reads are quoted in the design's §12. 2026-12-04: PR 4 is nat20-app's PR 8, with the folding legend and the Map dot (nat20-app #13, #14 §5.7 P3).
