# 0181. A character's sheet reads as plain lines

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Stas (a card in the project thread, 2026-12-30: plain text), as Claude recommended; he had asked for TOON, compared with TRON

## Context

The table gives a character's sheet to its player at every new session, and to the suggester at every question. As JSON it is 1,100 to 1,900 tokens, a third to a half of what the suggester reads. A study of small open models found that they read TOON and TRON less accurately than JSON (arXiv 2605.29676), so the formats were compared on our own sheets first.

Four sheets of levels 2 to 4 were asked about on Sol low, 27 to 31 questions each: bonuses, what is left, what is prepared, what is carried, and counts over the whole sheet. Each was asked twice in each format. Then 12 of the suggester's own questions from a recorded game were asked again in each format.

| Format | A sheet, average | Right answers | A suggester's question, average |
|---|---|---|---|
| JSON | 1,775 tokens | 238 of 238 | 3,680 tokens |
| TOON | 1,407 (-21%) | 238 of 238 | 3,529 (-4%) |
| TRON | 1,443 (-19%) | 238 of 238 | 3,478 (-5%) |
| Plain lines | 1,087 (-39%) | 238 of 238 | 3,180 (-14%) |

The suggester stayed silent on 3, 3, 2 and 4 of the 12 questions; 12 are too few to tell the formats apart by that.

## Options

### A. JSON, as now
- Pro: nothing to write.
- Con: the longest.

### B. TOON
- Pro: a Rust library exists.
- Con: a sheet is mostly single values and short lists, so it saves half of what plain lines do.

### C. TRON
- Pro: as B, a little better on the suggester's question.
- Con: no Rust library.

### D. Plain lines
- Pro: the shortest; no library; words such as "back after a Long Rest" instead of field names.
- Con: a new field needs its line, which a test asks for.

## Decision

D. All four read without a mistake, so length decides.

## Consequences

`crates/nat20-table/src/sheet_text.rs` writes the lines for the players and the suggester. The Narrator, who asks for a sheet now and then, still reads JSON. Together with one cache a game (decision 0180) the gain is small for the players and largest for the suggester, whose question is new each time.

## Revisit when

An agent misreads its sheet in a game, or a long table of equal rows has to be shown to a model: that is where TOON is at its best.

## Sources

`tasks/continuous-improvement/AGT-215.md`; [TOON](https://github.com/toon-format/toon); [TRON](https://tron-format.github.io/).
