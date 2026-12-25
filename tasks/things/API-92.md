---
type: Task
id: API-92
title: "The core pin after the Things rules"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done (design PR 18): the pin after ENG-87 to ENG-91, ITM-8 and ITM-9, with T7's replay of the Mill's and the road's fights. Lowest layer: table test.

## Status

done 2026-12-25. The pin moved with each rules PR instead of once: tables #922, #925, #933, #935 and #942, and New trades' #944 after them. It does not wait for CHR-30 any more: arrows are not counted (Stas, 2026-12-24), so a pack without arrows silences no bow.

T7, recorded fights compared before the first Things pin (before table #922) and on core 0f31d9d, request by request. The road's fights and the party's (`escort`, `road_cards`, `m4_party`, `spawn`) replay with the same events. `duel`, `allies`, `encounter`, `merchant_death` and `scene_deeds` keep every event they had and add only Sap (Weapon Mastery) and the conditions that Unconscious brings. The Mill's two, `m5_fights` and `m3_trail`, did not replay: Weapon Mastery changed who stands, so they were recorded again at seeds 176 and 88 in table #922, with the same ends (both fights won; the goblin surrenders). No change in any of them comes from an item. The closing pin (API-95) makes this comparison again. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
