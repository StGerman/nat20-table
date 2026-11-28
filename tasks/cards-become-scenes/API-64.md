---
type: Task
id: API-64
title: "Contract: put_decision, DeckState.drawn, scene_loaded.drawn, DecisionOpen and the widened CardPending"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Design §11, PR 3, under Rule 1; all additive (Rule 2).

Done means:
- The DM command `put_decision{}` moves `drawn` to `pending`, or is rejected with `NoCard`.
- `DeckState.drawn: Option<String>` with a default, so every saved roster reads; `scene_loaded` gains a DM-only `drawn`; reject reason `DecisionOpen`; `CardPending` covers an open drawn scene.
- Protocol §4 states the meaning changes (a pick loads the entry's scene; an arrival draws before it loads; the scout looks at the draw; a fight with a drawn scene's people settles on its branch), and the visibility table places `drawn` and the problem block in DM view only (Rule 3).
- Fixture `drawn_scene.jsonl` as design §11 lists it; one CHANGELOG line; `npm run gen` committed.

Check: `check:contract` and the fixture's replay once ENG-52 lands: test, no model.

Waits on: nothing in code; may run beside MAP-42.

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 15 to 16 USD; Stas's review about 0.5 h.
