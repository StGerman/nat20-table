# 0138. A scene can write a deed when it loads

- **Status:** Accepted
- **Date:** 2026-12-13
- **Decided by:** Stas (thread "Rework The Silent Mill after story review", 2026-12-13 07:24Z, answer to question 1), from Astr's outside review of *The Silent Mill*

## Context

The Wendford cards, Wenna's `remembers` line and the green's picture all read `wenna_saved`. On main 3f5775f the only thing that wrote it was `cellar_fight`'s `on_end: won`. A deed comes only from an outcome the engine resolves (a check, a fight, a death, a card), so:

- buying Wenna from Gritch (a `give`, no fight) never wrote it;
- on the river route the cellar is won before the yard fight, so a party that then fell in the yard had `wenna_saved` written although Gritch's band took her back down.

Every way the prose brings Wenna home, and only those, ends in Scene 6.

## Options

### A. A scene writes deeds when it loads (`on_load`)
- Pro: deterministic, and testable with no model: a fixture and a unit test cover every route.
- Pro: puts the deed where the outcome is, the walk home, not on one of three ways to get there.
- Con: a contract change (an additive field).

### B. The Narrator writes it with `remember` (API-68, amendment A)
- Pro: no new scene field; API-68 is wanted anyway.
- Con: the ransom's deed would depend on the model calling `remember`; the river route's wrong deed stays, since the cellar's `won` still writes it.

## Decision

A. `SceneFile.on_load` lists deeds the world remembers right after the scene's `scene_loaded`, by the party carried in. The Mill's `s6_wrap_up` writes `wenna_saved`; `cellar_fight` writes nothing.

## Consequences

- Contract 1.0.0-dev.83 (additive), fixture `scene_on_load.jsonl`, protocol §5 Deeds.
- `wenna_saved` is written on the ransom route and on the river route only when the party gets home; the m13 design's line "at `combat_over` of `cellar_fight`" (§2, §3) is replaced by this record. It stays a marker.
- A dead Wenna on the walk home (MAP-31) would still write it; MAP-31 decides what Scene 6 does then.
- API-68 is still needed for facts earned without a roll (`boss_warned` at the river door).

## Revisit when

A scene can be entered from a path that does not share the outcome its `on_load` names.

## Sources

- Triage note: `/mnt/project-files/engine/mill-review/2026-12-12-review-triage.md` (project files).
- `scenarios/the_silent_mill/prose/s5_mill_cellar.md`, the scene's ends; `s3_mill_yard.md`, "After the cellar".
