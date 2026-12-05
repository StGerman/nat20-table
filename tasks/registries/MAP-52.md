---
type: Task
id: MAP-52
title: "The chapter page's drawing: the place's drawing in the page's inks, which one the table says"
pri: P2
dest: Ours
size: S
state: partial
area: "7. Maps and scenario (E7)"
---

nat20-app design §7.2 "A new place turns the page" and §15 rows 22 to 29 (nat20-app #36; Stas 2026-12-05 13:45Z: «Строить рисунок на странице главы? ДА»). A new place's chapter page opens with the drawing its map place has on the party's map, or one drawn for the page alone (Wendford's well, Saltmouth's two gulls), repainted in the page's inks and baked for both themes.

Done means:
- `npm run map:chapter` bakes `worlds/wend/chapter/<theme>/<id>.webp` from `tools/mapgen/input/drawings/` (the page's own under `page/`, which never go onto the map): the Dead Man's pencil as `ink-2` at 1.7 times its weight, the company's ink (blue on the drawing) as `ink`.
- `worlds/wend/chapter/drawings.json` says which drawing each map place opens with: the mill's dog until the party has fought or seen yield goblins and wolves, then the wolf over it; Saltmouth's quiet gull the first time in a game, the squawking one after; the Highsteads' hands; Wendford's well, kept after the stocks.
- A stretch of road takes the next place on the way that has a drawing, else the nearest from where the caravan set out.
- `SeatPlace.drawing { light, dark }` carries it, and `/art` serves `chapter/<world>/<theme>/<id>.webp` once the place names it, never a state the game has not reached.
- The app draws it on the chapter page, centred, up to 132 high (nat20-app).

Check: `game/test/chapter-drawing.test.ts` (which drawing, the road's walk, every drawing baked) and `game/test/art.test.ts` (served once named, the wolf not before): tests, no model. The look on the phone: a person (Stas).

## Status

partial: the table half (bake, book, wire field, art route) is in this row's PR; the app half (the page drawing it) follows in nat20-app. "A later opening" counts this game only: a saved party's earlier visits are not remembered yet.
