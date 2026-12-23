---
type: Task
id: MAP-39
title: "Place records: one file per place, scenes name their place and spots, the pack's plates list goes"
pri: P1
dest: Ours
size: L
state: partial
area: "7. Maps and scenario (E7)"
---

Design §4.2 and §4.3, PR 2. The 8 places that the 14 scenes draw get one record each in `worlds/wend/places/<id>.json`; the 8 stock places are not in this row (design §9.8, Stas 2026-11-28).

Done means:
- Each record: `id`, `in`, names, `ground`, `look` and `look_ru` by Zoya, `anchors[]` with `kind` and, on props, `footprint_ft`, `solid`, `cover`, `height_ft`, and `leads_to` on a door (Stas 2026-11-23: from the first commit); `pictures[]` with `time`, `when`, `people`, `shows`, `shows_ru`, `focus`; `plans[]` by time and theme.
- Every scene of the three packs drops its `anchors` and names `place`, `spots` and `anchors_used` (filter and rename, never move). The party's starts become `spots`.
- One Wendford green: the Mill's and the wagon packs' wells become one position; every change of position is listed in the PR.
- `scenarios/the_silent_mill/plates/index.json` goes; its pictures move beside the place records; `game/src/pack/places.ts` reads `worlds/<world>/places/`.
- Pictures in the pack: all seven Mill pictures in the new scene style, Stas's picks of 2026-11-28 («новый стиль для всех сцен»; `/mnt/project-files/assets/generations/scenes-v1/picks/`), replacing the four older ones in the pack; the Snitt storeroom with `when: snitt_yielded`. Highsteads, Wendmouth and the road on title pages (the two Wend pictures there, the Millbeck bridge and the roadfolk fire, belong to cards, not places). Painted plans only for the green and the yard.

Check: every anchor id a scene uses survives, every move listed: test, no model (exit row 1). The place rules: record, layout, looks in both languages, every prop's geometry fields, no start spot within 5 ft of a prop, no lettered spot, every named file present: test, no model (`pack:check`, exit row 2). Zoya reads each look, picture and plan against its scene: a person.

Takes over CON-26's open items on the road and yard pictures.

## Status

partial (2026-11-28, branch `table/registries-map-39-place-records`):
- 8 records in `worlds/wend/places/`, with looks by Zoya and three line fixes after Vera (fallback), geometry fields on every prop, `leads_to` on every door, pictures in pick order and plans for the green and the yard.
- The skeletons name `place` and `anchors_used` per scene; the scene files' `anchors` are generated (`npm run pack:places`, Stas's card 2026-11-28: "Generated, checked like npm run gen"), so the engine's scene format is unchanged. `pack:check` fails on a stale file, an unknown anchor, a door to no place, a spot within 5 ft of a prop or a lettered one, and a missing picture or plan.
- One green: the wagon packs' four anchors move by (-10, -10) into the Mill's frame; every distance inside a scene is unchanged.

Open: `plates/index.json` and `places.ts` move to the records with the picture pick and `SeatPlace` (PR 3), so the page keeps its four old plates until then. From Zoya's read, for Stas: the mill lane anchor stands east (x +40) where the s1 prose and the plans put it west past the oak; the s2 success line says the lookouts are "watching the lane", against the s3 ambush line; the green's Russian name is «площадь» (Stas, 2026-11-28; every «луг» for the green changed with it); the green-after picture's crutch has fork tines.

Written 2026-11-28 from `docs/design/registries-and-picture-book-design.md` §11, after Stas accepted its §9 recommendations (card in the thread, 2026-11-28).

2026-12-04 (table PR "MAP-39 painted plans on the seat"): plan records gain `frame_ft` (west, east, south, north in feet, north up), fitted by hand to where the gate, the mill door, the trough, the kennel and the woodpile are drawn on the yard, and the well, the oak and the reeve's porch on the green (error up to about 4 ft); a test holds every non-edge anchor inside it. `SeatPlace` gains `plan_art { light, dark? }` for the time of day and `plan_frame_ft`, sent only with it; `/art` serves `plans/<world>/<file>` once named. The old `plates/index.json` went with AGT-159 (table #587). Open: Zoya's four questions above, for Stas.

2026-12-23 (table PR "Russian place names in a Russian game"): the seat got every place's English name, look and picture words whatever the run's language (Stas's phone run of 2026-12-23 showed "Wendford green" over a Russian story); `Cast::pictures_in` now reads them in the run's language.
