---
type: Task
id: CON-31
title: "People, the person card and «Лист» in the app"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §7.5, #14 §5.7 P4 (PR 7). In StGerman/nat20-app. Needs CON-28 and CON-42's art route.

Done means:
- People: portrait tiles in the groups the table already words ("With you", "You have met", "No longer alive", "Only heard of"). A face only once met: a person only heard of gets an initial in a dashed ring, the table sends no portrait for them, and the art route refuses the file.
- The person card as a sheet: the portrait large, the name in Literata, `look`, where they were last, and "Remembers" with what the table recorded; the picture's `shows` as the VoiceOver label.
- «Лист»: the hero's sheet from the dock's portrait, as grouped rows from the seat's data.

Check: the groups, a heard-of person with no face and no file, the card, «Лист»: test, no model (SwiftPM on tapes, UI tests; the art route's refusal in CON-42's test). Tour pictures: a person (Stas). Vera on a card: a person.

What this row held before, the old shell's colours and the Mac's right page, is gone with the shell (decision 0113) and moves to CON-39 with the Mac's wide window.

## Status

todo. Written 2026-11-28 from `docs/design/registries-and-picture-book-design.md` §11. Rewritten 2026-12-04 for the native app after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design): the page is frozen (decision 0113), and this row is built in StGerman/nat20-app.

2026-12-05, UI sweep (Stas: «Зачистим сразу все что устарело»): done in StGerman/nat20-app #23 (merged): People in the groups `/кто` uses, a face only once met, the card with «Помнит».
