---
type: Task
id: CON-28
title: "The native table's frame and the screens before it; the WebView leaves the app"
pri: P1
dest: Ours
size: L
state: done
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §7.1, §7.6, §8, §9; #14 §5.1 to §5.4, §5.6, §5.9; #15 §4.2 to §5.3, §7, §9 (PR 4); decisions 0098 and 0113. In StGerman/nat20-app. After CON-44 and CON-41; merges only after CON-37 is played on today's app.

Done means:
- Theme: the Fine Print tokens light and dark, Literata (with `OFL.txt`) for everything the Narrator says and the system font for the table, the 16 Lucide marks (ISC licence beside them) always with a word, "Roll no. 11" / «Бросок № 11» while the log keeps `r11`.
- The frame: the bottom bar of four (Story, Who's where, Map, People) with the swipe over the first three, the top (leave, place, Settings), the dock "Moves first" for every prompt with its fold to one line when no question is open; a plain story of rows by beat.
- Before the table: Sign in (words only until OpenAI says yes about its mark), Table link with the VisionKit scanner and Last table, the deep link's "Sit at this table?", Settings in three groups, Credits with the SRD 5.2.1 attribution, the notices.
- `AppFlow`, `TableStore`, `ArtCache`; the last table's link moves to the Keychain.
- Out of the app in the same PR: the WebView path of `TableScreen.swift`, `reloadIfGone`, `TableLink.pageURL`, `ConnectScreen.swift`, and `ios/SignInSpike/` with its workflow if still there. No switch back.

Check: the entry states, a table code and a foreign code fed to the scanner, a deep link from outside, the camera refused, leave and return, the dock folded and whole: test, no model (UI test on the simulator). Tour pictures light and dark, English and Russian, default and largest text, next to the design canvas: a person (Stas). Vera reads the new lines: a person. Stas scans the code on his Mac and sits: a person.

## Status

todo. Written 2026-11-28 from `docs/design/registries-and-picture-book-design.md` §11. Rewritten 2026-12-04 for the native app after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design): the page is frozen (decision 0113), and this row is built in StGerman/nat20-app.

2026-12-05, UI sweep (Stas: «Зачистим сразу все что устарело»): done in StGerman/nat20-app #20 (merged): the native frame, sign-in, Table link with the scanner, Settings, the WebView gone; UI tests 9 of 9. Stas has since scanned his Mac's code and played on his iPhone. Vera's read of the app's Russian lines goes to the app's open UI list, not this row.
