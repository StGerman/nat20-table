# 0124. A drawn scene plays on the text-scene machinery; no deck is generated from scenes

- **Status:** Proposed
- **Date:** 2026-12-11
- **Decided by:** Stas, card in the thread "Mark code to delete after CON-56" (2026-12-11 14:51Z): «Сцена без колоды». Earlier the same day he dropped the road deck as a requirement (F11) and asked to keep travel, trade and quests while the cards go (13:59Z). Claude recommended it. Accepted on merge.

## Context

Decision 0109 turns every card into a scene but keeps the deck as the engine's format: `pack:scenes` regenerates the deck files byte for byte from the scenes (milestone exit row 1), and the choices and effects must equal today's (row 6). The engine's card code stays whole under it: deck file types, card choice views, card draws, own move on a card, card votes. The deletion audit of 2026-12-11 counts about 4,460 lines held by the deck requirement (F11); under 0109 as written almost none of them go. Decision 0115 already lets the Narrator stand a scene from its text and the engine write its deeds.

## Options

### A. The drawn scene plays like any text scene; only the draw and the typed effects stay
- Pro: one way to play a scene; the deck file format, card views, own move on a card and card votes go (about 2,400 lines of the 4,460); the draw by zone and moment and the decision's typed effects keep what the road needs.
- Con: the milestone's oracle rows (deck files byte-equal, choices and effects equal today's) must be rewritten; MAP-42 and ENG-52 change before they start.

### B. As 0109: the deck is generated from scenes and stays the engine's format
- Pro: the milestone's rows stand as written; the oracle is a byte compare.
- Con: "removing cards" changes only where they are written; the engine keeps all its card code.

## Decision

A. The Narrator's random draw by zone and moment and the decision with its typed effects stay; everything that exists only because a card was a separate format goes. Supersedes 0109 in part: its generated deck files and the exit rows that compare against them.

## Consequences

- `tasks/cards-become-scenes/`: exit rows 1, 2, 6 and 12 and MAP-42's deck regeneration and `pack:check` rows are rewritten by the design's revision before MAP-41 starts (decision 0118's freeze puts the build after the cutover anyway). `pack:check` itself was dropped on 2026-12-11 (F21): a pack that does not load fails at load.
- ENG-52 reads the draw from the scenes, not from deck files; API-64's `put_decision` and `DeckState.drawn` stay.
- Own move on a card (0083's road half) and card votes (0062) go with the card format; 0062's "the human votes first" carries over to the decision a drawn scene puts.

## Revisit when

A drawn scene needs something a text scene cannot hold besides its draw and its decision.

## Sources

Deletion audit "Code to delete after CON-56" (F11 rows); `docs/design/cards-become-scenes-design.md`; decision 0115.
