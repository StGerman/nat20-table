---
type: Task
id: MON-29
title: "A scripted foe that reaches nobody comes for the party, and a burning one drops and rolls"
pri: P1
dest: Ours
size: S
state: todo
---

`scripted_action` ends the turn when no attack is in reach or range and no target can be reached this turn. Two rats stood still from round 3 to round 6.

Done: design rules W1 to W4 and F6. Seeded fights that change are re-recorded, and the PR says which and why. Exit rows E4 and E7.

Lowest layer (decision 0080): conformance fixture.

## Status

todo. Filed 2026-12-29 from `docs/design/what-never-worked-design.md` §12 PR 9. Waits on API-118 (`stays`). It builds the "moves toward its nearest target" half of MON-26: the PR edits MON-26 to what is left, a foe that walks to a spot it can shoot from.
