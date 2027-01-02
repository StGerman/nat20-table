# 0189. The clerk says his own lines, and the table keeps the form

- **Status:** Proposed
- **Date:** 2027-01-02
- **Decided by:** Stas, decision card in the project thread, 2027-01-02 ("Все его реплики", over "Без своих вопросов" and "Только имя"), after his ask in the project chat the same day, in the book with a hero he had named «Уизли»: «А как насчет больше свободы для нашего Клерка?». How it is done is Claude's proposal, and the design waits for his read; whether the frame stays written is still his to say (design §10, question 3).

## Context

On a visit with the model the clerk already writes the answers the screen offers, his line on a tapped answer and on own words, the description and the build (decisions 0121, 0147). The rest is the book's written text, the same for every hero: his line on the name ("{name} the Second", said by `Visit::answer_name` for a tapped and a typed name alike), the seven questions, "Just as you say." after the pronoun, the lines on a species or trade from the unfolded list, and his own questions, which exist for three trades of twelve.

The day before, Stas let the Narrator go in five places (decision 0182): the Narrator decides, and the engine keeps the facts. The book has facts of its own that code keeps: seven fields, the ids the build reads, the hero's own words as said, the oath word for word, the one strike.

## Options

### A. Leave it
- Pro: every line a first-timer meets was read by Vera.
- Con: every hero is "the Second"; a typed "Cornelius the Second" is written "the Second the Second"; nothing he says at the name follows from the name.

### B. Free only the name
- Pro: the smallest change, and it answers the line Stas was looking at.
- Con: the next fixed line is met at the next question. The questions and the pronoun's word stay the same at every visit.

### C. His lines and his questions are his; the table keeps the form and the frame
His line on every answer, his words for each question, and a question of his own to any trade. Code keeps the fields, the ids, the hero's words, the oath, the strike, the reading and the hard rules on a line. The frame stays written ("I ask, you answer.", "That you?", "Sign.", the reading, the line after the strike, the leaving line), and the written book stays whole as the fallback.
- Pro: the visit follows the hero from the first answer. It adds two calls the player waits for at most, and every free line has a written one behind it.
- Con: his questions are no longer text that Vera read in advance; the table cannot check that his words ask the field of his move. Both are read on live visits.

### D. Everything is his, the frame and the reading too
- Pro: no written line left.
- Con: the reading must quote the hero and his own observations exactly, or the strike offers a line that was never said. The frame's sameness is its point, and two of its lines are promises the game keeps.

## Decision

C, Stas's pick, as `docs/design/clerk-freedom-design.md` has it (rules F1 to F4, K1 to K8). It is built in steps that each play alone, so B is its first step and the work can stop there.

## Consequences

- `prompts/clerk.md`: "you say that line exactly" and "say them as written" go; the written questions become the measure of plainness. The fences that held because a line was written by hand are said in it (design §4, "What his prompt must now say"). His leave to join two questions goes.
- `choose` gains `ask`, `name` gains his line, the model's moves gain `own`; `arrivals/lines.json` is not cut.
- Own-hero design §4.1 to §4.3 are brought up to it as each step lands.
- A visit on the model keeps a record (design §6), so that a fallback can be counted.
- Exit row 4 of the own-hero design (a visit with no model plays the written book) keeps its meaning.

## Revisit when

A live visit shows a question that asks for something other than its field, a first-timer who does not know what to answer, or more than one turn in ten falling back to the book.

## Sources

- Design `docs/design/clerk-freedom-design.md`; `docs/design/creation-and-prologue-design.md` §4.1 to §4.3.
- Decisions 0121, 0147, 0182.
- `crates/nat20-table/src/arrivals.rs` (`answer_name`, `between`, `answer_written`), `crates/nat20-table/src/agents/clerk.rs`.
