# 0167. A raised hand comes with its line

- **Status:** Accepted, 2026-12-28
- **Date:** 2026-12-27
- **Decided by:** Stas (card «Влить», 2026-12-28), the day after a game played on it. They picked the trial from a ranked list of speed-ups: «Первая, вторая и шестая вместе» (thread "Speed up a round at the table", 2026-12-26). The way it is built is Claude's proposal.

## Context

Out of a fight an AI player who wants to speak costs two model calls: a hand wake that answers `SPEAK`, then a floor wake that says the line (decisions 0039, 0049). The hand wakes run side by side, the floor wakes one after another, so every raised hand adds a call of about 3 s to the human's wait.

The second call seldom changes anything. In four games of the Mill a hand already said what it was raised for. On the floor the player then said that line again almost word for word 57 times of 103, said it otherwise 29 times and dropped it 17 times.

Most models write the finished line into the hand already, though the prompt asked only for a word and a reason. In the two Mills of 2026-12-26 every raised hand on Sol (28) and on Terra (19) held one. Kit on Astra did not: his eight hands said what he meant to say («Предложу торговке взять хлеб под моё поручительство»), or nothing.

Option B was played first: a Mill of 14 minutes with no human and every AI on Sol low (`the_silent_mill-2026-12-26T23-35-43-884Z`). Its talk rounds took 3.1 s in the median, against 5 to 7 s before. But 64 hands of a hundred went up to speak, where other games have 20 to 44, and four players who can't hear each other wrote one line: in four rounds of 28 all four said the same («Бертил говорил, под ольхами проток, он выведет к задней двери»).

## Options

### A. As before: a raised hand, then the floor
- Pro: each speaker hears everyone before them, and can drop a line somebody has said.
- Con: one call more for every speaker, in a row.

### B. Every hand's line is heard as written
- Pro: the fastest: one call for a speaker instead of two, and all of them at once.
- Con: the chorus above. Nobody can drop a line another has just said.

### C. As B, but a small model reads the lines together and drops a repeat
- Pro: covers B's weak side.
- Con: a call more in each round with two hands up, and a model that judges the players' words.

### D. The round's first line is heard as written, the others take the floor (chosen)
- Pro: the wait for the first line is gone, and everyone after it hears it before they speak, as in A. In the replay of 32 recorded rounds it keeps about two thirds of B's gain: 1.4 s of idle time a round instead of 2.2 s. The second speaker thinks while the first one's line is still being written on the page. Played on a second Mill with no human (`the_silent_mill-2026-12-27T00-22-35-296Z`, 63 talk rounds): no two players said the same thing, 40 hands of a hundred went up to speak until the party ran out of road, and in a round where somebody spoke the page had written every line and the next question after 17.0 s, where the same round with a floor wake for its first line would have taken 20.5 s.
- Con: a round with three speakers still has two calls in a row. In that game 17 of the 40 hands that waited for the floor then said nothing: they had heard their line from somebody else, or had no more use for it.

Stas's game on it, everyone on Sol low (`the_yellow_flag-2026-12-27T07-06-15-840Z`, 26 talk rounds, played to the end), against his Mill of the evening before on Astra under the old rules (32 rounds), in medians: the first new line came after 3.1 s instead of 6.4 s, the seconds of a round with nothing new to read fell from 13.7 to 9.2, and the next question opened after 15.7 s instead of 18.3 s. 26 hands of 70 went up to speak. One line of the game came twice in one round, and from the floor, not from a hand: Kit asked the clerk to write in the rest of the money right after Torva had asked for it.

## Decision

D.

- **The answer.** `PASS`, `ACT: <the deed>`, `SPEAK: <the line>`, or `BOTH: <the line>` with the deed on the next line. `SPEAK to <handle or name>: <the line>` speaks to one person, as `say` does with `to`. No reason is given any more.
- **The order** is as before: the named players, then the raised hands in seat order, shifted by one each round.
- **The line that came with a hand is heard only while nobody has spoken in the round.** After that its player gets the floor, hears what was said, and says the line or drops it. A named player's words count too.
- **The floor stays as well** for a hand without a line, a `BOTH` whose deed can't be told from its line, and a line the speech guard refuses.
- **The prompt** puts `PASS` first and says that a line another would write just as well is no reason to raise a hand.

Every raised hand is still heard, so decision 0049 stands but for its floor wake to the first one.

## Consequences

- The report counts these lines apart (`hand_lines`), beside `floor_wakes`.
- Party talk's design, §4.2 and §4.3, says the same.
- Tested with no model: `floor::tests` for how an answer is read, and `table_loop::talk::tests` for the first line, a line with a deed, the player after it, and a hand that still gets the floor.
- A model that writes what it means to say, as Astra did, would have that read out as its line. The prompt now asks for the line word for word, and Kit on Astra keeps to it: asked his 24 recorded hands of 2026-12-26 again under it (gpt-6.3-astra low), he went up to speak 13 times, each time with a finished line.

## Revisit when

A game shows players repeating each other in one round, first lines that read worse than those said on the floor, or more than half of the hands going up. Then back to A.
