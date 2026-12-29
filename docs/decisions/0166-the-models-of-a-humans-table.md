# 0166. At a human's table the Narrator and Kit play on Astra, everybody else on Sol

- **Status:** Superseded by [0172](0172-a-humans-table-plays-on-sol.md)
- **Date:** 2026-12-26
- **Decided by:** Stas, thread "Try Sol for the Narrator", 2026-12-26: every AI player on Sol low (card, 17:55Z), the suggested moves on Sol low (17:57Z), then «А давай Кита и Рассказчика на Astra 6.3 low» (17:59Z).
- **Amends:** 0112, which kept the Narrator and the players on gpt-6.1-terra; it still holds for an all-AI table.

## Context

AGT-198 tried gpt-6.2-sol on effort medium for the Narrator and Kit at a human's table. Stas played two Mills on it, on 2026-12-25 and 2026-12-26, and said after the first: «Сол великолепен! Кит просто мастер игры очень нравится».

The second game (run `the_silent_mill-2026-12-26T14-39-01-990Z`, 68 minutes, 579 model calls), its tokens from Langfuse at OpenAI's API list prices. The ChatGPT plan pays, so the dollars only compare. A Sol token costs twice a Terra one and an Astra token four times a Sol one, in dollars and in the plan's credits alike. The last column is a calculation on the same tokens, not a game.

| Seat | Played on | Cached input | Cost | Cost as decided |
|---|---|---|---|---|
| Narrator | Sol, medium | 98% | $1.61 | $6.45, Astra low |
| Kit | Sol, medium | 96% | $0.41 | $1.63, Astra low |
| Ilsa | Terra, low | 95% | $0.13 | $0.25, Sol low |
| Bren | Terra, low | 95% | $0.12 | $0.24, Sol low |
| Suggested moves | Terra, low | 3% | $0.10 | $0.19, Sol low |
| All | | | $2.36 | $8.76 |

- About 90% of the Narrator's cost is the history it reads, so a lower effort saves little.
- One model call took 2.2 s at the median and 4.1 s at p95 for Kit on Sol, 2.7 and 5.7 s for the Narrator on Sol, and 4.5 and 15.9 s for the suggested moves on Terra, which missed their limit at 6 of 25 questions. The calls differ in what they read and in cache, so this points to Sol and does not prove it.
- Five short calls to Astra low on Stas's ChatGPT sign-in, 2026-12-26: all answered, 4 of 4 repeats read the cache, about 2.4 s a call from the cache; Sol medium took about 1.5 s on the same test the day before.
- The plan: OpenAI estimates 18 to 150 messages in five hours on Plus for Astra 6.3 and 17 to 180 for Sol 6.2, while its credit rates put Astra at four times Sol. Which of the two a game follows is not known, and no response says the share it took.

## Options

### A. The Narrator and Kit on Astra low, everybody else on Sol low (chosen)
- Pro: the strongest model tells the story and plays the party's clever one.
- Con: about 3.7 times the cost of the game Stas played; on Plus the limit may end a game before its end.
- Con: Astra has not been played at the table, and a short call to it is slower than to Sol.

### B. The Narrator and Kit on Sol medium, everybody else on Sol low
- Pro: what Stas played and liked; about $2.70 a game.
- Con: no step up for the Narrator.

### C. Only Kit on Astra low
- Pro: about $3.90 a game.
- Con: the Narrator, whom the player hears most, stays where it is.

## Decision

A. At a table with a human the Narrator and Kit play on gpt-6.3-astra low, every other AI player and the suggested moves on gpt-6.2-sol low. An all-AI table and the arrivals clerk stay on gpt-6.1-terra.

## Consequences

- `LiveOptions::for_seat` holds the choice, and `run.json` names each model.
- If the plan does not carry a whole game, C is the first step back.

## Revisit when

- the plan's limit stops a human's game; or
- the Narrator's p95 goes over 6 s or an AI player's over 10 s; or
- OpenAI changes the price or the limit of either model.

## Sources

- https://developers.openai.com/api/docs/pricing, https://developers.openai.com/api/docs/models/gpt-6.3-astra and https://learn.chatgpt.com/docs/pricing, read 2026-12-26
