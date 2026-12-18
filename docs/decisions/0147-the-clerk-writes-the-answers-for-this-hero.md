# 0147. The clerk writes the book's answers for this hero

- **Status:** Proposed
- **Date:** 2026-12-18
- **Decided by:** Stas, decision card in the own-hero build thread, 2026-12-18 21:25Z ("Model writes every answer"), after his first visit on the phone and his question «Так ворос почему все варианты предзаполнены, мы можем динамически их генерировать на основе предыдущих ответов?»

## Context

The arrivals book (design `docs/design/creation-and-prologue-design.md` §4.1) offers written answers to every question. They live in `arrivals/lines.json` with the clerk's written line and objection for each, in English and Russian, by pronoun (AGT-182). On Stas's first visit on the phone (2026-12-18) the screen showed every written answer at once: twelve pasts, most of them for trades the hero did not have, and thirteen "one thing" claims. Nothing in them followed from what he had already said. Behind the species and the trade sits a rules id, from which the hero is built (§4.9, decision 0121). The model already writes the clerk's line on the player's own words and the description.

## Options

### A. The model writes the free questions only
Name, origin and the one thing get three answers written for this hero. The pronoun, species and trade stay written lists.
- Pro: the rules ids stay where they are written; less model text to check.
- Con: half the book still reads like a form, and the species and trade lists don't follow the hero either.

### B. The model writes every answer
All seven questions get answers written for this hero. Each answer carries the id the book writes (a species, a trade, one of the twelve origins as its anchor). Code checks the ids, and the written pool is the fallback.
- Pro: the whole book follows the hero. Lists drop to three (four for the trade), so the wall of answers goes. The model's line answers them as it answers own words today.
- Con: answer text is the model's and can't be read by Vera in advance; the ids need a check; a failed turn must fall back cleanly.

### C. The model picks from the written answers
The lists stay written and checked, and the clerk shows only the three or four that fit the hero so far.
- Pro: no new text; every answer keeps its written line.
- Con: the answers are still the same few dozen for every player; it fits rather than writes.

## Decision

B, Stas's pick. The answers ride on the turn in which the clerk picks his next question, so a visit makes no more model calls than today. The written pool stays as the fallback for a failed turn and as what a test with no model plays.

## Consequences

- Design §4.1 gains "The answers are his, written for this hero". §9 lists what the thread drafted (three per question, four for the trade, the anchors, one claim against the hero at the one thing).
- The table: the clerk's `choose` turn returns the answers with their ids (`answers: [{id, text}]` beside `move`, checked by the tool and then by the table; the pronoun gets as many answers as the run's language has). `Visit` offers them in place of the written pool, drops an answer with an id off the list, and falls back when too few are left. His line on a generated answer comes from his `say` turn, as for own words. The seat's types are unchanged and its behaviour is not (Rule 1: protocol, the arrivals fixture, the changelog, the app's goldens): the answers come as the `suggest` rows a scene uses, taped and sent again after `resume` as a scene's are, and a tapped row comes back as text with its number, from which the table reads the id it kept (Stas, 22:31Z: reuse the scenes' suggestions component).
- The app: the book page drops its own answer list and shows the scene's dock (rows over the own-words field); the reading's strikes stay on the margin lines.
- Exit row 4 (no model) keeps its meaning: it plays the written pool.
- Owed: Vera's side-by-side read of whole visits on the model against the written pool, before rows close.

## Revisit when

Vera or a live visit shows the generated answers flatter or blur more than the written ones, or a visit falls back more than once in ten turns.

## Sources

- Design `docs/design/creation-and-prologue-design.md` §4.1, §4.3, §4.7, §4.8, §9.
- Decisions 0119, 0121.
- table #843 (the name taken out of own words, same evening).
