---
type: Task
id: MON-29
title: "A scripted foe that reaches nobody comes for the party, and a burning one drops and rolls"
pri: P1
dest: Ours
size: S
state: done
---

`scripted_action` ends the turn when no attack is in reach or range and no target can be reached this turn. Two rats stood still from round 3 to round 6.

Done: design rules W1 to W4 and F6. Seeded fights that change are re-recorded, and the PR says which and why. Exit rows E4 and E7.

Lowest layer (decision 0080): conformance fixture.

## Status

done 2026-12-30. Rules W1 to W4 and F6 in the monster policy (`adapter/game/policy.rs`); `far_foes.jsonl` is E4 and E7, and `m5_fights.jsonl` is recorded again, since its two cellar rats now come for the party. MON-26 keeps the half that is left: an archer that steps aside for a clear shot.
