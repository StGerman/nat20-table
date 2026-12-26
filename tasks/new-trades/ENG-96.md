---
type: Task
id: ENG-96
title: "A shoved creature stops short of whoever stands behind it"
pri: P2
dest: Fork
size: S
state: todo
---

Core stops a push at a wall and at nothing else (`DisplacementTemplate::get_trajectory` in `systems/geometry.rs` casts its ray against the world only). A goblin pushed 10 feet toward Maren lands on the very spot she stands on. The New trades design's rule M7 says "as far as free space allows".

Core also doesn't say whether a creature was pushed or pulled, so the seat's one line for both is "sent flying", which fits an Ettercap's Reel badly.

Done: a push or a pull ends at the last free space on its way; a test for a creature in the way and for one beside it; the adapter can tell a pull from a push.

Lowest layer (decision 0080): a test with no model (core).

## Status

todo. Filed 2026-12-26 from CON-127.
