---
type: Task
id: MAP-41
title: "The drawn-scene format: a scene gains optional draw, problem and decision, and loading the pack holds design §3"
pri: P1
dest: Ours
size: S
state: todo
area: "7. Maps and scenario (E7)"
---

Design §6 and §15, PR 1. Today a card is a separate format and a scene cannot be drawn; no scene written now can carry a deadline or a decision.

Done means:
- The skeleton `Scene` (`game/src/pack/adventure.ts`) gains optional `draw`, `problem` and `decision` blocks (design §6); the game reads `worlds/<world>/scenes/`.
- From decision 0115 (text scenes design §3.2, §3.6): a drawn scene is a text file `scenes/<id>.md`; `draw` and `decision` are typed in its header in today's choice format; `problem` is text, with `settled_by` keyed by choice id and `because` by deed id inside it, so rule 14 still finds them. The reader is MAP-45's; this row adds the drawn-scene rules to the load.
- Loading the pack refuses a drawn scene whose blocks the contract's drawn-scene entry (API-64) does not take, or that breaks a design §3 rule a load can see.
- Three examples written out by Zoya: `millbeck_bridge`, `rufus_offer` and one Wendford arrival, each timed (risk 5: the timing prices MAP-43).
- Nothing reads the blocks in play. New scenes may be written to §3 from this PR on.

Check: the pack loads with the three examples and refuses a planted scene for each §3 rule a load can see: test, no model.

Waits on: nothing. May land now, beside Sign in with ChatGPT. From 2026-12-04: MAP-46's proof passing (decision 0115).

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 12 to 14 USD; Stas's review about 0.3 h.

2026-12-04, decision 0115 (`docs/design/text-scenes-design.md`, table #599): the format becomes the text file of design §3.2 and §3.6; waits on MAP-46. Repriced 10 to 12 USD (was 12 to 14: the reader moves to MAP-45); Stas's review about 0.3 h, unchanged.

2026-12-11, decision 0124 (Stas's card 14:51Z; folded into this milestone at his word 15:04Z, table #692): the drawn-scene rules are checked at load, since `pack:check` was dropped (F21).
