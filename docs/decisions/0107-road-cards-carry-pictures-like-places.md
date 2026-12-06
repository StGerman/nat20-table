# 0107. Road cards carry pictures the way places do; scene and card become one entity later

- **Status:** Superseded in part (rules 1 to 3) by [0117](0117-road-card-pictures-dropped.md)
- **Date:** 2026-11-28
- **Decided by:** Stas, on a card in the scene pictures thread, 2026-11-28 19:28Z: «Как сводим сцену и карточку?», option «Плюс слияние позже». Before the card he wrote that he wants a card to use the same picture mechanism as a scene, because to him they are the same thing, and that he would like them to become one entity. Accepted on merge.

## Context

Two of Stas's picks, the Millbeck bridge and the roadfolk fire, are pictures for road cards, not for scenes. The registries design (`docs/design/registries-and-picture-book-design.md`) gives pictures only to place records. A road card has no place record. It names a zone, and 29 of today's 50 cards stand on a stretch of road, not at a place.

Facts checked on main 86639f7:
- A scene loads an engine field and is played freely over many turns. A card is one moment with 2 or 3 written choices and typed effects, drawn from a deck by zone and watch, or written by the Narrator during play.
- A card's fight is played on the current scene's field (`game/src/play/wagon-table.ts`: at the wagon or `ahead`).
- The page gets a scene's picture through `SeatPlace` and a card through `SeatCard`, which has no picture.

## Options

### A. Card pictures in the place record's shape; scene and card stay apart
- Pro: one picture shape and one pick for both; small, and it lands in the milestone's PR 3.
- Pro: it closes CON-27's open case, where a held scene's picture came early during a road card.
- Con: two entities remain, each with its own reader.

### B. A, plus Lev designs one entity for scene and card as a later milestone (chosen)
- Pro: the player gets the pictures now, and the merge gets a design of its own before any code.
- Con: the merge design costs Lev's time, Zoya's board and Vera's read, and the milestone after this one.

### C. One entity now; card pictures wait for it
- Pro: no interim shape.
- Con: the deck reader, the Narrator's card pick, the seat's card, the page, 14 scenes and 50 cards all move, and every exit is played again (0043), all for a change the player sees only as pictures.

## Decision

B. Rules:
1. A road card carries `pictures[]` in the place record's shape. The table picks from them with the same function as a place's pictures, when the card is played.
2. A card's picture obeys the place pictures' Rule 3 limits (design §5.3): it shows only what the card's text tells, nothing countable that the text does not count, and no hint of a choice gated by `if` or `unless`. Zoya reads each one before it ships.
3. A card's picture reaches the seat with its card, never before, and opens no chapter.
4. A card the Narrator writes during play has no picture.
5. Scene and card as one entity is a separate milestone after "People, places and the picture book", designed by Lev and accepted by Stas before any row.

## Consequences

- Design §5.5, AGT-159 (the pick, the wire, the first two pictures with Zoya's `shows`) and CON-29 (the picture in the line).
- The merge has no row yet. Its design comes first.

## Revisit when

- The merge design is accepted: then this record is superseded by it.
- A card's picture contradicts the narration in a run. `shows` then needs Zoya again, or the picture goes.
