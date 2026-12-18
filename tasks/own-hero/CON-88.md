---
type: Task
id: CON-88
title: "The arrivals book page, the level-up page and the skip line in the app (own hero, design §7 E8)"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Design §4.1, §4.9, §7 E8, in nat20-app (`app:` PR): the arrivals book page in the title-page layout picked for sign-in (T2), with the offered answers, own words, the reading and the one strike; the level-up page (the recommended pick marked where a level leaves a real choice, words only where it leaves none); the skip line «Играть готовым героем: Брен, сержант наёмников» / "Play a ready-made hero instead: Bren, a sergeant of hired blades"; a silhouette per trade until portraits. No number on any page.

Done: lowest layer a test with no model (reducer goldens, screen snapshots light and dark); then exit row 9 (a person: Vera on the pages, then a friend).

## Status

partial. 2026-12-18, table side: the visit's own-words option carries `act: own_words` and each strike at the reading `act: strike{observation}`, and the page names the field he asks now (`asking`, protocol §10), so the app can draw the field, mark the line asked and strike the line the player touches; Stas picked page A on the canvas (the book is the page, 2026-12-18). The level-up options carry their name, summary and `about.recommended` for the level-up page. The app's book and level-up pages are nat20-app #70. From decision 0147 the answers to his question reach the app as `suggest` rows (CON-90), so the book page shows them in the scene's dock, rows over the own-words field, and sends a tapped row as text with its number: an `app:` PR with the goldens of that table commit, lowest layer the reducer goldens. The skip line is still to come. Earlier: Lane C, after CON-90 (the visit's seat events and their Swift types). The level-up page can start after CON-92 on the seat's `LevelUp` today. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.
