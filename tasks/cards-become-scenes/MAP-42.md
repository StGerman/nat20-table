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
- A one-time conversion turns the 50 cards (39 world, 4 `odda.json`, 7 `fenn.json`) into text scenes `scenes/<id>.md` (decision 0115, design §3.2), the ask taken from `text`.
- `pack:scenes` regenerates the deck files in today's format and one engine scene file per drawn scene per pack (`scenes/<entry id>.json`, 89 files): the bare scene of its place with the typed `checks` of the drawn scene and of the pack's scene at that place (text scenes design §3.6); `pack:check` refuses an id both use.
- People are placed by the Narrator (MAP-45), not written into the file; `pack:check` refuses a drawn scene whose `here` lacks whoever asks or a person a choice's fight names (Col and Dunn on the bridge).
- `pack:check` fails on a hand-edited or stale deck or scene file, a drawn scene id a pack scene shares, and a `fight.from` that is no anchor of the base scene.

Check: exit rows 1 and 2: test, no model.

Waits on: MAP-41. From 2026-12-04: MAP-45 and MAP-46's proof (decision 0115). From this PR on new cards are written only as scenes.

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 30 to 32 USD; Stas's review about 0.5 h. Rule 14's "incomplete problem block" check turns gating in MAP-43, which writes the 47 blocks (design §8 rule 14).

2026-12-04, decision 0115 (`docs/design/text-scenes-design.md`, table #599): the generated files become the bare scene plus typed checks; people are the Narrator's; `pack:check` holds `here`. Repriced 24 to 28 USD (was 30 to 32: no people in the generated files); Stas's review about 0.5 h, unchanged. Exit row 2 of `milestone.md` ("base scene plus its people") no longer matches this row.
