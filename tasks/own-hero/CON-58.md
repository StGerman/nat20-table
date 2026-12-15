---
type: Task
id: CON-58
title: "The hero's things at the seat: three groups, a line for each, the search and found lines"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

The sheet's equipment today is one run of item names with "(в руках или на себе)" after each, from `sheetRu`, and the rest of the sheet says «вы» (nat20-app `docs/inventory-design.md` §1).

Done, as that design's §4 (variant C, Stas 2026-12-06) and §9 PR 3: `SeatSheet` gives «При тебе», «В мешке» and «Кошелёк» («On you», «In your pack», «Purse») right under the health row, before the numbers (Stas 2026-12-10), in «ты»; each thing has one line of what it is for in our own words (Rule 7) and, for a thing taken from a foe, where it came from, from the `ledger` entry that moved it; `ru` and `en`. After a fight the seat offers one search line while a fallen foe is unsearched, and a quiet found line names what `loot` moved into the hero's pack. A companion's potions are never shown (Stas 2026-12-10; protocol §5). Lowest layer: a test with no model (seat data, goldens).

## Status

todo. Written 2026-12-10. Dependency text of 2026-12-14: the TS seat is gone (CON-55 done; CON-56's PR 2, table #726, removed `game/`; CON-56 itself stays partial until CON-60), so nothing here is frozen. The sheet's wire is `SeatSheet` in `crates/nat20-seat-contract/src/table.rs` (Rule 1: the seat contract, its fixtures in `contract/seat/`, then `xtask gen` for the app's Swift types), built in `crates/nat20-table`. The `loot` and `give` commands are on the engine wire today. The foe-taken line (where a thing came from) waits on API-69, which stays in the backlog (P2): until it lands, that line is left out and the rest ships. `contract/seat/goldens/` is frozen until the app owns its words (CLAUDE.md, N22), so the no-model test is a seat-contract fixture and a `crates/nat20-table` test, not a new golden. N22 was dropped by Stas on 2026-12-11 (the table no longer writes the seat's sentences, CON-56's Status): the three group names, the item lines and the search and found lines may then be the app's words in CON-59, with only the data on the seat wire; the thread says which split it builds in the PR before it starts.

2026-12-12: P1, Stas 2026-12-11 18:32Z («CON-58 и CON-59 = P1»), as part of the own hero; API-69 and AGT-171 not included.

2026-12-14: moved from `tasks/backlog/` into `tasks/own-hero/` on Stas's words of 2026-12-14 21:01Z: «Запускай "Свой герой" и пролог до 3-го уровня, вместе с сумкой и листом героя (CON-58/59) - но пожалуйста жди ревью от Copilot минимум 1 прогон». Lane C in `docs/scope/your-own-hero-scope.md` §8; waits on nothing else.

2026-12-14: done in table PR "The hero's things on the sheet" (branch `table/own-hero-con-58-bag-on-the-sheet`). The split: the seat sends the data and its lines (`SeatSheet.things`, `purse`; `Situation.search`; the found line), the app lays them out (CON-59: the groups under the health row, the rows that open, the buttons). The foe-taken line comes from the human's own `loot` ledger entries, so it does not wait on API-69. A foe that surrendered and still stands gets no search line (the seat can't tell it from the view); the player can say it in words. The place of the loot is not in the line yet. Vera read the lines (verbatim in the PR); her fixes are in.
