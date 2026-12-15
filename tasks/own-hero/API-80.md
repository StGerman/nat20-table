---
type: Task
id: API-80
title: "A scene's light: the header sets the engine's ambient light, in the state and at the seat (own hero, design §7 E11, its table PR)"
pri: P1
dest: Ours
size: M
state: done
area: "1. API contract and server (E1 follow-ups)"
---

Design §5 and §7 E11, the second of its two PRs: a scene's header names its light (Bright, Dim, Darkness); loading the scene sets core's ambient light (ENG-54, core #108, pinned); the light is in the state and on the seat wire as public data (Rule 3: a creature's Darkvision only on its own sheet). Rule 1 in one PR: the engine contract and the seat contract with fixtures, CHANGELOG, `xtask gen`, then the adapter and the table. Never said by the Narrator: by the header.

Done: exit row 5's contract half (a creature without Darkvision attacks as Blinded in Darkness, one with it does not, a lit Torch ends it within its radius). Lowest layer: a test with no model (a contract fixture).

## Status

done 2026-12-14 (contract 1.0.0-dev.86). A scene file's `light` (`bright`, `dim`, `darkness`) sets core's ambient light on load; `get_state` carries it in every view, left out while Bright; the seat's `Situation` carries the human's; a text scene's header takes `light` (and API-79's `endings`) into the generated scene JSON. Fixture `darkness.jsonl`: in `dark_cellar` Bren (no Darkvision) attacks a goblin with Disadvantage and the goblin (Darkvision) hits back with Advantage; in `dark_cellar_torch` Bren lights a Torch from his pack and attacks normally. `item_used` reads "lights a Torch" / «зажигает» for a light. Left: one light per scene, no walls or shadows (core); Kobold Sunlight Sensitivity stays words (CHR-18); the Narrator gets the light from the header in MAP-62.

Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`.
