# 0190. After the clerk's line, the suggester offers the replies

- **Status:** Proposed
- **Date:** 2027-01-02
- **Decided by:** not decided. Stas asked in the own-hero thread on 2027-01-02: «добавить поддержку подсказчика» ("add support for the suggester"), of the arrivals book. The option below is Claude's proposal (design §10, question 2): Stas has seen the question and not answered it, and the design stands on it until he does.

## Context

Decision 0147 reused the scenes' suggestions on the screen, not the agent behind them: the clerk writes the answers to his own question, and they come as the seat's `suggest` rows. After his line on an answer nothing is written for this hero. The screen offers «Промолчать», the field, and a written objection only where his line was a written one, which on the model is the name alone. The game of the book is to answer him back, and that is the one moment with no example of it.

The scenes have a suggester (AGT-181): an agent with its own prompt, one call a question, three rows or silence, a 15 second limit, a log of what was offered and sent, and Dina's reading of it (decision 0165).

## Options

### A. The clerk writes the replies with his line
His `say` turn also returns three replies.
- Pro: no extra call; he knows best what his line invites.
- Con: he writes both sides of the argument, and a reply he wrote is one he already has an answer to. His line waits for the replies. His prompt must then hold two voices for a third kind of text.

### B. The scenes' suggester writes them
A second agent, with a part of `prompts/suggest.md` for the book, reads what the page shows and writes three rows in the hero's voice, or none.
- Pro: the hero's side is written by somebody who is not the clerk, and he answers it as he answers anything typed. The rows come while the player reads his line. The seat's states, the limit, the log and Dina's reading are built.
- Con: one more call for each such line, on the player's plan; a second prompt to keep; the visit needs a run folder. A row that is sent cannot be struck, unlike his line, so the prompt must keep a row from giving the hero a past, a feeling or a confession (design S7).

### C. Written objections only
- Pro: nothing to build; each was written with its answer.
- Con: once his line is his own (decision 0189), a written objection no longer fits it.

### D. The suggester writes every row, the answers to his questions too
- Pro: one writer for the hero's voice.
- Con: those answers carry ids the build reads and arrive with the question (0147). They would come seconds after it, and working code would be written again for no line the player sees differently.

## Decision

B is proposed, for the moment after his line only (design rules S1 to S6). The answers to his questions stay his (0147). After a written line, which is a fallback or a visit with no model, the written objection is offered and no call is made.

## Consequences

- The visit's pack carries a second agent; `prompts/suggest.md` gains a part `# book`, and the scenes' part is not touched.
- `contract/protocol.md`: a `book` ask after a "but" may be followed by `suggest` `waiting`, then rows or none. The seat's types do not change.
- nat20-app: the book page shows the dock's waiting stripes.
- A row that is sent is the hero's own words, so it is read back at the reading.

## Revisit when

Dina's or Vera's read shows rows that put a claim in the hero's mouth the player would not make, or the share of replies typed in the player's own words falls after the rows come in.

## Sources

- Design `docs/design/clerk-freedom-design.md` §3 to §6.
- Decisions 0147, 0156, 0165, 0166, 0172.
- `crates/nat20-table/src/suggest.rs`, `crates/nat20-table/src/table_loop/suggested.rs`; nat20-app `docs/picture-book-design.md` §7.1.
