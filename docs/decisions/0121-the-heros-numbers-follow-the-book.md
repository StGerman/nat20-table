# 0121. The hero's numbers are chosen after the visit, to fit the book

- **Status:** Proposed
- **Date:** 2026-12-10
- **Decided by:** Stas, in the project chat, 2026-12-10 23:04Z; on merge. «Да меняет! Но не так как ты ожидаешь: мы наоборот смотрим на то что получилось и выбираем максимально полезные для отыгрыша персонажа числа».

## Context

Decision 0119 left one question open: whether anything the player says in the clerk's arrivals book moves the hero's numbers. The visit is a game of "Yes, but" in words (design `docs/design/creation-and-prologue-design.md` §4.3), the player is shown no number in it, and an earlier card (2026-12-10 19:59Z) kept every effect in the rules inside the choices SRD 5.2.1 leaves open. Lev's read of an earlier form found that a lever pulled answer by answer can be gamed and can leave a level 1 hero unplayable (8 on Constitution).

## Options

### A. Words only
- Pro: nothing to build; no way to game the visit.
- Con: "a strong wizard" is written in the book and absent from the sheet.

### B. The best score follows a named ability, answer by answer
- Pro: the player's word has an effect at once.
- Con: only the players who name an ability get it; it turns the visit back into pulling levers, which round 10 threw out.

### C. Chosen once, after the visit, from the whole entry (chosen)
- Pro: every hero gets a sheet that fits what was said, own words included; nothing in the visit is a lever; the player still sees no number in the tower.
- Con: one more model call and a check in code; the fit is a judgement and needs its own test rows.

## Decision

C. When the book closes, the table reads the whole entry and makes the picks the SRD leaves open so that the hero is good to play as written. Which picks are fitted, who proposes and who checks, and the two limits are in design §4.9; they are the thread's draft and are listed in its §9 as not yet his word.

## Consequences

Design §4.9, build row E18 and exit rows 10 and 11. The trade's template becomes the default and the fallback. Rule 4 is untouched: nothing is rolled or ruled. No rows until Stas says.

## Revisit when

A played hero's sheet reads against their book, or players ask to see or change the picks.

## Sources

Design `docs/design/creation-and-prologue-design.md` §4.9; decision 0119.
