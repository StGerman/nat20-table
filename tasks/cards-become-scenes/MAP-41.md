---
type: Task
id: MAP-41
title: "The drawn-scene format: a scene gains optional draw, problem and decision, and pack:check holds design §3"
pri: P1
dest: Ours
size: S
state: todo
area: "7. Maps and scenario (E7)"
---

Design §6 and §15, PR 1. Today a card is a separate format and a scene cannot be drawn; no scene written now can carry a deadline or a decision.

Done means:
- The skeleton `Scene` (`game/src/pack/adventure.ts`) gains optional `draw`, `problem` and `decision` blocks (design §6); the game reads `worlds/<world>/scenes/`.
- `pack:check` validates the blocks through the engine's deck validator and enforces design §3 rules 1 to 11.
- Three examples written out by Zoya: `millbeck_bridge`, `rufus_offer` and one Wendford arrival, each timed (risk 5: the timing prices MAP-43).
- Nothing reads the blocks in play. New scenes may be written to §3 from this PR on.

Check: `pack:check` accepts the three examples and fails on a planted scene for each §3 rule: test, no model.

Waits on: nothing. May land now, beside Sign in with ChatGPT.

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 12 to 14 USD; Stas's review about 0.3 h.
