# 0167. A raised hand comes with its line

- **Status:** Proposed
- **Date:** 2026-12-26
- **Decided by:** Stas, by `/lgtm` on this record's PR, after a game played on it. He picked the trial from a ranked list of speed-ups: «Первая, вторая и шестая вместе» (thread "Speed up a round at the table", 2026-12-26). The way it is built is Claude's proposal.

## Context

Out of a fight an AI player who wants to speak costs two model calls: a hand wake that answers `SPEAK`, then a floor wake that says the line (decisions 0039, 0049). The hand wakes run side by side, the floor wakes one after another, so every raised hand adds a call of about 3 s to the human's wait.

The second call seldom changes anything. In four games of the Mill a hand already said what it was raised for. On the floor the player then said that line again almost word for word 57 times of 103, said it otherwise 29 times and dropped it 17 times.

Most models write the finished line into the hand already, though the prompt asks only for a word and a reason. In the two Mills of 2026-12-26 every raised hand on Sol (28) and on Terra (19) held one, and this decision's reader takes all 47 apart without a miss. Kit on Astra did not: his eight hands said what he meant to say («Предложу торговке взять хлеб под моё поручительство»), or nothing.

A replay of 32 rounds of the Mill of 2026-12-26, with no model, puts the round's idle time (seconds with nothing new to read) at 13.7 s in the median as played, 10.7 s with everyone on Sol low, and 6.4 s with the line in the hand on top of it.

## Options

### A. As before: a raised hand, then the floor
- Pro: each speaker hears everyone before them, and can drop a line somebody has said.
- Con: one call more for every speaker, in a row.

### B. The hand carries the finished line, and the table hears it as written (chosen)
- Pro: one call for a speaker instead of two, and all of them at once.
- Con: players who answer at the same moment can't hear each other, so two may say the same thing. The 17 dropped lines were mostly this.

### C. As B, but a small model reads the lines together and drops a repeat
- Pro: covers B's weak side.
- Con: a call more in each round with two hands up, for a fault nobody has seen yet with B's prompt.

## Decision

B, on trial.

- **The answer.** `SPEAK: <the line>`, `BOTH: <the line>` with the deed on the next line, `ACT: <the deed>` or `PASS`. `SPEAK to <handle or name>: <the line>` speaks to one person, as `say` does with `to`. No reason is given any more.
- **The order** is as before: the named players, then the raised hands in seat order, shifted by one each round.
- **A player somebody has spoken to since** answers that on the floor instead of saying the line they had ready. Every address still hands the floor on (decision 0040).
- **The floor stays for the rest:** a player who was named, a hand without a line, a `BOTH` whose deed can't be told from its line, and a line the speech guard refuses.
- **The chorus** is the prompt's to prevent: a line one of the others would say just as well is theirs.

This replaces decision 0049 for a hand that comes with its line. Every raised hand is still heard.

## Consequences

- The report counts these lines apart (`hand_lines`), beside `floor_wakes`.
- Party talk's design, §4.2 and §4.3, says the same.
- Tested with no model: `floor::tests` for how an answer is read, and `table_loop::talk::tests` for a line, a line with a deed, a player spoken to, and a hand that still gets the floor.
- A model that writes what it means to say, as Astra did, would have that read out as its line. The prompt now asks for the line word for word; Kit on Astra is not tried yet.
- Before the trial a short game with no human checks it on Sol low (AGT-205).

## Revisit when

A game shows players repeating each other in one round, or lines that read worse than those said on the floor. Then C, or back to A.
