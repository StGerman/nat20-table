---
type: Task
id: CON-58
title: "The hero's things at the seat: three groups, a line for each, the search and found lines"
pri: P1
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

The sheet's equipment today is one run of item names with "(в руках или на себе)" after each, from `sheetRu`, and the rest of the sheet says «вы» (nat20-app `docs/inventory-design.md` §1).

Done, as that design's §4 (variant C, Stas 2026-12-06) and §9 PR 3: `SeatSheet` gives «При тебе», «В мешке» and «Кошелёк» («On you», «In your pack», «Purse») right under the health row, before the numbers (Stas 2026-12-10), in «ты»; each thing has one line of what it is for in our own words (Rule 7) and, for a thing taken from a foe, where it came from, from the `ledger` entry that moved it; `ru` and `en`. After a fight the seat offers one search line while a fallen foe is unsearched, and a quiet found line names what `loot` moved into the hero's pack. A companion's potions are never shown (Stas 2026-12-10; protocol §5). Lowest layer: a test with no model (seat data, goldens).

## Status

todo, after API-69 for things taken from a foe. Written 2026-12-10. `game/src/seat-wire/` is frozen since CON-49's first merge, so this is built in Rust with the seat (CON-49, CON-53) or after the cutover.

2026-12-12: P1, Stas 2026-12-11 18:32Z («CON-58 и CON-59 = P1»), as part of the own hero; API-69 and AGT-171 not included.
