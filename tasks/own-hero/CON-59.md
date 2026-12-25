---
type: Task
id: CON-59
title: "The bag in the app: things that open, «Выпить», «Дать…», the search line"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done, nat20-app, as `docs/inventory-design.md` §4.3 and §9 PR 4, drawn on the canvas page Carry: the sheet's things open in place to their line; out of a fight, «Выпить» only while the hero is hurt and «Дать…» only for carried things (worn and wielded gear never changes hands, `give` answers `not_carried`), with a party panel of faces, names and health words; every button sends the hero's own words for the Narrator; the search line in the dock; the found line in the story; in a fight the rows show their line only. Lowest layer: a test with no model (reducer goldens, screen snapshots light and dark against the canvas); then Stas plays the yard on the iPhone.

## Status

done 2026-12-25 with CON-118, nat20-app `app/the-bag` (Stas's play of the yard on the iPhone comes with his next game): «При тебе», «В мешке» and «Кошелёк» on «Лист», a thing opens in place, «Дать…» asks whom, the search line in the dock, the found line opens the sheet. The healing potion's button comes from the table, only for a hurt hero (table #955).

todo, after CON-58 (its seat fixtures and the Swift types `xtask gen` makes from them). Written 2026-12-10.

2026-12-12: P1, Stas 2026-12-11 18:32Z («CON-58 и CON-59 = P1»), as part of the own hero; API-69 and AGT-171 not included.

2026-12-14: moved from `tasks/backlog/` into `tasks/own-hero/` on Stas's words of 2026-12-14 21:01Z (quoted in CON-58). Built in nat20-app (`ios/FinePrint/`, `Packages/TableKit/`), a PR there with the `app:` prefix. Stas plays the yard on the iPhone after it merges: about 0.3 h, counted in the milestone's price.
