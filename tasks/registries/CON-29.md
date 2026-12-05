---
type: Task
id: CON-29
title: "A new place or picture opens a chapter; a person met sits in the line"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §7.2, #14 §5.7 P1, #15 §6.3 (PR 5). In StGerman/nat20-app. Needs AGT-159 (with `look`, `focus` and `shows` on the wire) and CON-28.

Done means:
- A chapter opens when the place or its picked picture changes: the picture full bleed around `focus`, at most 70% of the screen's height, a scrim, the name in Literata; parallax 0.85, at most 8%, none under Reduce Motion. An unpainted place gets the title page: the name and its `look` in italics.
- A drop cap on the first narration after the opener and the 44 pt face of a person met for the first time in the chapter, in one TextKit paragraph view.
- A road card's picture in the line, opening no chapter.
- The roll token opens what was rolled and by whom; the wireframe die plays the player's own roll once, with the engine's number.
- The fields this needs are Swift's own (decision 0113): a `table:` PR sends the data with a tape, then this row builds them in `Screen` with tests on that tape.

Check: an opener once per place and again on a changed picture, the title page, the drop cap, a meeting, a card's picture with no chapter, nothing before the narration that opens the scene, Reduce Motion: test, no model (SwiftPM on tapes, and UI tests). Tour pictures next to the canvas: a person (Stas). Vera on a title page and a meeting: a person.

Takes over CON-27's open items on the drop cap and meetings.

## Status

todo. Written 2026-11-28 from `docs/design/registries-and-picture-book-design.md` §11. Rewritten 2026-12-04 for the native app after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design): the page is frozen (decision 0113), and this row is built in StGerman/nat20-app.

2026-12-05, UI sweep (Stas: «Зачистим сразу все что устарело»): partial. Built in StGerman/nat20-app #21 (drop cap, faces, the 44 pt face where the reader meets a person), #35 (the page turns, pictures fetched ahead) and #25. Open: a road card's picture in the line (0107, with AGT-159), `look` on the title page once the table sends it, the s3 yard picture in the pack (app #21).
