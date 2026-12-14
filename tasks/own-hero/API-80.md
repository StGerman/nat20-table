---
type: Task
id: API-80
title: "A scene's light: the header sets the engine's ambient light, in the state and at the seat (own hero, design §7 E11, its table PR)"
pri: P1
dest: Ours
size: M
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Design §5 and §7 E11, the second of its two PRs: a scene's header names its light (Bright, Dim, Darkness); loading the scene sets core's ambient light (ENG-54, core #108, pinned); the light is in the state and on the seat wire as public data (Rule 3: a creature's Darkvision only on its own sheet). Rule 1 in one PR: the engine contract and the seat contract with fixtures, CHANGELOG, `xtask gen`, then the adapter and the table. Never said by the Narrator: by the header.

Done: exit row 5's contract half (a creature without Darkvision attacks as Blinded in Darkness, one with it does not, a lit Torch ends it within its radius). Lowest layer: a test with no model (a contract fixture).

## Status

todo. Lane A, after API-79 (both touch the contract and `generated/`; serial saves a rebase). The core half, ENG-54, is done. MAP-62 waits on it. Kobold Sunlight Sensitivity (CHR-18) needs sun told from other Bright Light, which core's one light does not do; that stays words until a row asks for it. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.
