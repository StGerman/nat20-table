---
type: Task
id: MAP-56
title: "A painted plan for every place, required"
pri: P2
dest: Ours
size: M
state: done
area: "7. Maps and scenario (E7)"
---

The app draws "Who's where" over a painted plan only when the place record has one (`plan_art` with `plan_frame_ft`, MAP-39). Of the places the Mill plays in, only `wendford_green` and `mill_yard` have plans; `mill_road`, `mill_storeroom` and `mill_cellar` in `worlds/wend/places/` have `"plans": []`, so those scenes show anchors and dots on a blank page. Stas's phone game of 2026-12-13 (nat20-runs `runs/the_silent_mill-2026-12-13T20-49-46-097Z`) found it in the cellar fight («нашел только отсутствующую карту»).

Stas, 2026-12-17: every scene has a map, and the map is required. The Wend road, the Highsteads and Saltmouth had no plan either.

Done: a plan for each place a scene stands in, day light, day dark and night light, made by the `fine-print-art` skill's rules and picked by Stas; `plans[]` and `frame_ft` in each record, fitted to the drawn anchors as MAP-39 did for the yard; a place record without the three plans, or with a frame that leaves out an anchor that is not an edge, is refused by the pack check (test, no model: `pack::place` unit tests and `pack_check`).

## Status

todo. Found in CON-55 row 5.

2026-12-17: done. Plans for `mill_road`, `mill_storeroom`, `mill_cellar`, `highsteads_yard`, `river_road` and `wendmouth_quay`: FLUX 3 edit of our own label-free layout render with the yard's day plan as the style reference; the dark sheets and the lampless nights (road, Mill road) are the yard's own light-to-dark and light-to-night colour transform, so they match it; the Highsteads and Saltmouth nights are FLUX edits with the place's one light. Indoors the night plans are the day ones (one lantern lights the room at any hour). Frames are the renders' frames, about 4 ft off at worst like the yard's. The pick is Stas's merge of the PR; working files and the sheet in `assets/generations/scene-maps-v2/` of the project folder.
