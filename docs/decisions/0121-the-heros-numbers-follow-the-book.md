# 0121. The clerk builds the hero after the visit, to fit the book

- **Status:** Accepted (Stas, 2026-12-14 21:18Z, card "Yes, start code now")
- **Date:** 2026-12-10
- **Decided by:** Stas, in the project chat, 2026-12-10 23:04Z, and in the thread, 23:08Z to 23:19Z; on merge. «Да меняет! Но не так как ты ожидаешь: мы наоборот смотрим на то что получилось и выбираем максимально полезные для отыгрыша персонажа числа». Then: «Давай их тоже отдадим Клерку на прокачку. Пусть выберет лучший из возможных вариант под описание персонажа и может даже задать пару уточняющих вопросов».

## Context

Decision 0119 left one question open: whether anything the player says in the clerk's arrivals book moves the hero's numbers. The visit is a game of "Yes, but" in words (design `docs/design/creation-and-prologue-design.md` §4.3), the player is shown no number in it, and an earlier card (2026-12-10 19:59Z) kept every effect in the rules inside the choices SRD 5.2.1 leaves open. Lev's read of an earlier form found that a lever pulled answer by answer can be gamed and can leave a level 1 hero unplayable (8 on Constitution).

## Options

### A. Words only
- Pro: nothing to build; no way to game the visit.
- Con: "a strong wizard" is written in the book and absent from the sheet.

### B. The best score follows a named ability, answer by answer
- Pro: the player's word has an effect at once.
- Con: only the players who name an ability get it; it turns the visit back into pulling levers, which round 10 threw out.

### C. The clerk builds the hero once, after the visit, from the whole entry (chosen)
- Pro: every hero gets a sheet that fits what was said, own words included; nothing in the visit is a lever; the player still sees no number in the tower.
- Con: a check in code behind the model's picks; the build is a judgement and needs its own test rows; today's core leaves the Cleric and the Barbarian almost nothing to choose.

## Decision

C. When the book closes, the clerk reads the whole entry and makes the picks the SRD leaves open (scores, the background's bonus, skills, spells, the fighting style, arms) so that the hero is good to play as written, and he may ask a question or two of his own on the way. That code checks him, that arms come from a short list, and the two limits are in design §4.9; they are the thread's draft and are listed in its §9 as not yet his word. Levels 2 and 3 are not the clerk's: the table does them itself (23:17Z), and the player most likely still picks where a level leaves a real choice (23:19Z).

## Consequences

Design §4.9, build row E18 and exit rows 10 and 11. The trade's template becomes the default and the fallback. Rule 4 is untouched: nothing is rolled or ruled. No rows until Stas says.

## Revisit when

A played hero's sheet reads against their book, or players ask to see or change the picks.

## Sources

Design `docs/design/creation-and-prologue-design.md` §4.9; decision 0119.
