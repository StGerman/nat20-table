# 0172. A human's table plays on Sol, the Narrator and Kit too

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Stas, on a card in the thread "Speed up a round at the table" (2026-12-29, «Обоих на Sol»), against Claude's recommendation to move only Kit
- **Supersedes:** [0166](0166-the-models-of-a-humans-table.md). Like it, this amends 0112, which still holds for an all-AI table.

## Context

0166 put the Narrator and Kit on gpt-6.3-astra low before anyone had measured what a game takes from the ChatGPT plan. Two games Stas played as Bren under decision 0167's rules measure it, the plan's meter read before and after each sitting with no other run of ours beside them. The meter shows whole percents.

| | Sol low for everybody | Narrator and Kit on Astra low, the rest on Sol low |
|---|---|---|
| Run | `the_yellow_flag-2026-12-27T07-06-15-840Z`, whole | `the_silent_mill-2026-12-28T19-46-29-542Z`, all but the end of the last scene |
| Play | about 27 to 32 minutes, 26 talk rounds, one fight | 57 minutes, 39 talk rounds, two fights |
| Of a five-hour window (ChatGPT Plus) | 29%, about 1% a minute | 72%, about 1.3% a minute |
| Of the week | 4% | 11% |
| Until the human's next question, median | 15.7 s | 21.1 s |
| The Narrator's turn, median | 8.6 s | 13.0 s |
| The Narrator's line in a fight, median | 3.1 s | 4.4 s; two lines ran over 12 s, one was skipped |
| Kit on the floor / on his fight turn, median | 4.2 / 6.6 s | 7.7 / 10.2 s |

The games are different adventures, so the times compare roughly.

- The plan carries a whole game on Astra, so the limit does not force this choice. In the plan Astra takes 1.3 to 1.5 times what Sol does a minute, far less than its price a token (four times).
- Stas likes Astra's telling better («Астра мне нравится сильно больше», 2026-12-27) and had liked both seats on Sol medium («Сол великолепен! Кит просто мастер игры очень нравится», 2026-12-25).

## Options

### A. Everybody on Sol low (chosen)
- Pro: the shortest wait, about 16 s to the next question against 21.
- Pro: 1.3 to 1.5 times less of the plan's limit.
- Con: gives up the telling Stas prefers.

### B. Kit on Sol low, the Narrator stays on Astra low
- Pro: keeps Astra's telling; Kit is the slowest companion on Astra.
- Con: about 18 s to the next question (an estimate), and little saved of the limit.

### C. Both stay on Astra low
- Pro: the telling, and a whole game still fits one window.
- Con: 21 s to the next question, and a run beside the game can use up the window.

## Decision

A. At a table with a human every agent plays on gpt-6.2-sol low: the Narrator, all the AI players and the suggested moves. An all-AI table and the arrivals clerk stay on gpt-6.1-terra.

## Consequences

- One constant, `HUMAN_TABLE_MODEL` in `crates/nat20-table/src/live.rs`. No player has a model of their own any more, so that mechanism is gone, and a run's record no longer has `kit-model` and `kit-effort`.
- AGT-198 closes.

## Revisit when

- Stas misses Astra's telling at the table; or
- Astra's turns get as short as Sol's; or
- OpenAI changes the limit or the price of either model.

## Sources

- The card's thread and AGT-198. How the times were measured: decision 0167's trial scripts, project file `engine/round-speed/README.md`.
