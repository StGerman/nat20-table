---
type: Task
id: API-98
title: "A scene names up to three variants of who stands in it, and the engine's die picks one (`stands`)"
pri: P1
dest: Ours
size: M
state: todo
---

A scene that lists six kinds lets the Narrator stand all six.

Done: design §4.4, rules V1 and V2: the header's `stands`, up to three variants of at most two non-person kinds, one "Who is here" block each; the engine's world die picks; the Narrator gets only that block; `pack load` refuses a fourth variant, a third kind or a missing entry; a scene without `stands` loads as today.

Lowest layer (decision 0080): a test with no model (a seeded world); exit row 8.

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 3 (table #906). Waits on: nothing open for a scene a pack loads: the text-scene reader and its `draw` header are on main (MAP-45, `crates/nat20-table/src/pack/text_scene.rs`), which answers design §14's open question. A drawn scene plays its variant only after ENG-52 and AGT-164. The engine rolls the pick, and design §7 names no wire change for it: if the pick crosses the engine wire, Rule 1's order holds.
