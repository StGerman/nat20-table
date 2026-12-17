# Places

One record per place the Wend packs' scenes stand in (MAP-39, design `docs/design/registries-and-picture-book-design.md` §4.2): `<id>.json`, its anchors with their geometry fields, its pictures and its painted plans. A pack's skeleton names each scene's `place` and the anchors it shows (`anchors_used`, with an optional scene id and name of its own) and any `spots`; `nat20-dev pack places` writes the scene files' `anchors` from them, and `nat20-dev pack check` fails on a stale scene file.

- `pictures/`: Stas's picks of 2026-11-28 in the new scene style (FLUX 3 edit on fal, from our own NPC portraits; our generations, no WotC material), cut to 1200 by 1600 JPEG, at most 450 KB. Listed in pick order in each record. The Highsteads, Saltmouth, Wendford (for the Wend packs) and road pictures are Stas's picks of 2026-12-05 in the same style; the pick itself and the seat's use of them come with the next PR (design §5.1).
- `plans/`: the painted survey plans, required for every place (MAP-56): day light, day dark and night light; the app dims the light night plan on a dark sheet. The green and the yard are of 2026-11-24 (the two night-dark plans are left out: Zoya's read found three invented crates and a lantern on the green, and the lookouts' lights at the yard's woodpile). The other six are of 2026-12-17: FLUX 3 edits of our own label-free layout renders with the yard's day plan as the style reference, the dark and lampless night sheets by the yard's own colour transform; indoors the night plans are the day ones.

CC-BY-4.0, credit "nat20-table contributors".
