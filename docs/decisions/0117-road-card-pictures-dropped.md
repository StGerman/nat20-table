# 0117. Road cards get no pictures of their own; their paintings go to places

- **Status:** Proposed
- **Date:** 2026-12-05
- **Decided by:** Stas, in the thread "Clean up phone UI tasks", 2026-12-05 19:35Z («ок по всем»), on Lev's Won't Do list from his triage of the open phone UI items. Accepted on merge.

## Context

Decision 0107 gave road cards `pictures[]` in the place record's shape, as a stop-gap until scene and card became one entity. Decision 0109 then made every card a drawn scene, and a drawn scene stands at a place, whose picture the table already picks (AGT-159, tables #587 and #607; the pick counts an open card's cast). Stas also held road-card work until that merge (2026-12-04: «Карточки ждут слияния со сценами»). Nothing of 0107's rules 1 to 3 was built.

## Options

### A. Build 0107 as written
- Pro: the Millbeck bridge and the roadfolk fire get their paintings before the merge.
- Con: a second carrier (`SeatCard` with a picture, a picture in the line that opens no chapter) for two paintings that the merge moves onto places anyway.

### B. Drop card pictures; the two paintings become place pictures with MAP-44 (chosen)
- Pro: one carrier, the place; nothing built twice.
- Con: no bridge or fire painting until MAP-44; the road keeps `road-day` and `road-night`.

## Decision

B. A road card carries no picture of its own. The Millbeck bridge and the roadfolk fire become pictures of the toll bridge and the roadside camp places in MAP-44.

## Consequences

- Supersedes 0107's rules 1 to 3; its rule 5 was carried out by 0109.
- AGT-159 is done without its road-card half; CON-29 is done without the picture in the line; MAP-44 takes the two paintings.

## Revisit when

- A drawn scene that stands at no place needs a painting.
