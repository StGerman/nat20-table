# 0124. A drawn scene plays on the text-scene machinery; no deck is generated from scenes

- **Status:** Proposed
- **Date:** 2026-12-11
- **Decided by:** Stas, card in the thread "Mark code to delete after CON-56" (2026-12-11 14:51Z): «Сцена без колоды». Earlier the same day he dropped the road deck as a requirement (F11) and asked to keep travel, trade and quests while the cards go (13:59Z). Claude recommended it. Who decides at a drawn scene's decision: Stas's card in the same thread, 15:14Z, «Голос, без своего хода» (the vote stays, own move on a card goes; rejected: keeping own move until the stake is redone, and no vote, the human or the owner deciding alone). Folded into the cards-become-scenes milestone at his word, 15:04Z («решение 0124 давай объединим с «карты в сцены»»): its design and rows are revised in the same PR, table #692. It stays a record of its own because 0109 is accepted (table #536) and is superseded in part, not rewritten. Accepted on merge.

## Context

Decision 0109 turns every card into a scene but keeps the deck as the engine's format: `pack:scenes` regenerates the deck files byte for byte from the scenes (milestone exit row 1), and the choices and effects must equal today's (row 6). The engine's card code stays whole under it: deck file types, card choice views, card draws, own move on a card, card votes. The deletion audit of 2026-12-11 counts about 4,460 lines held by the deck requirement (F11); under 0109 as written almost none of them go. Decision 0115 already lets the Narrator stand a scene from its text and the engine write its deeds.

## Options

### A. The drawn scene plays like any text scene; only the draw and the typed effects stay
- Pro: one way to play a scene; the deck file format, the generator, the deck validator and own move on a card go, and card views are reworked for the decision (about 2,100 lines of the 4,460; the vote, about 250, stays); the draw by zone and moment and the decision's typed effects keep what the road needs.
- Con: the milestone's oracle rows (deck files byte-equal, choices and effects equal today's) must be rewritten; MAP-42 and ENG-52 change before they start.

### B. As 0109: the deck is generated from scenes and stays the engine's format
- Pro: the milestone's rows stand as written; the oracle is a byte compare.
- Con: "removing cards" changes only where they are written; the engine keeps all its card code.

## Decision

A. The Narrator's random draw by zone and moment and the decision with its typed effects stay; everything that exists only because a card was a separate format goes. At the decision the party votes as today, the human first (0062); own move on a card goes, because free play before the decision does what it did. Supersedes 0109 in part: its generated deck files, the exit rows that compare against them, and the own move it kept at the decision.

## Consequences

- Revised in the same PR (table #692): `docs/design/cards-become-scenes-design.md` (its header lists the sections), the milestone's exit rows 1, 2, 6 and 12, and MAP-41 to MAP-44, MAP-50, API-64, ENG-52 and AGT-164. `pack:check` itself was dropped on 2026-12-11 (F21), so its rows became load refusals. Decision 0118's freeze puts the build after the cutover, in Rust.
- The table reads the drawn scenes and hands the engine their `draw` and `decision` when the campaign starts (API-64); the engine stops reading `deck/*.json` (ENG-52). `put_decision` and `DeckState.drawn` stay.
- Own move on a card (0083's road half) goes; the vote (0062) stays at the decision a drawn scene puts. The Rust table's card code is marked `DEPRECATED(AGT-164)` in table #694.

## Revisit when

A drawn scene needs something a text scene cannot hold besides its draw and its decision.

## Sources

Deletion audit "Code to delete after CON-56" (F11 rows); `docs/design/cards-become-scenes-design.md`; decision 0115.
