---
type: Task
id: MAP-42
title: "The generator pack:scenes: the 50 cards become drawn scenes, and the deck files and 89 engine scene files are generated from them"
pri: P1
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Design §6, §7 and §15, PR 2. Today the deck files are written by hand and a card has no field of its own.

Done means:
- A one-time conversion turns the 50 cards (39 world, 4 `odda.json`, 7 `fenn.json`) into scenes in `worlds/wend/scenes/<zone>.json` and the packs' `scenes[]`, the ask taken from `text`.
- `pack:scenes` regenerates the deck files in today's format and one engine scene file per drawn scene per pack (`scenes/<entry id>.json`, 89 files): the base scene of its place plus its people.
- Every person a choice's fight names stands as a neutral creature with `npc` at the fight's `from` anchor (Col and Dunn at `ahead`).
- `pack:check` fails on a hand-edited or stale deck or scene file, a drawn scene id a pack scene shares, and a `fight.from` that is no anchor of the base scene.

Check: exit rows 1 and 2: test, no model.

Waits on: MAP-41. From this PR on new cards are written only as scenes.

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 30 to 32 USD; Stas's review about 0.5 h. Rule 14's "incomplete problem block" check turns gating in MAP-43, which writes the 47 blocks (design §8 rule 14).
