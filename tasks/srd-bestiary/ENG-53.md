---
type: Task
id: ENG-53
title: "Restrained in core, the first core PR of SRD tier 1"
pri: P1
dest: Fork
size: S
state: done
area: "1. Engine (core fork)"
---

Core has no Restrained condition: on fork `master` a695bdb (2026-12-11, after the upstream sync) `assets/registries/effects/conditions/` holds Exhaustion, Incapacitated, Paralyzed, Poisoned and Prone only. The SRD bestiary's monsters and The Godmother's web both lay it.

Done: Restrained as SRD 5.2.1 words it, in core's own registry tree on `master` (Rule 6): Speed 0 that can't increase; attack rolls against the creature have Advantage and its own attack rolls have Disadvantage; Disadvantage on its Dexterity saving throws. Registry JSON over code, as `prone.json` is; a test in `core/tests/` per clause; its row in `docs/PROGRESS.md`; the table pin moved in its own `table:` PR (Rule 5). What lays or ends it (Web, a net, a grapple's escape) is the work of the box that brings that monster, spell or item, not this row. Lowest layer: a test with no model.

## Status

done 2026-12-12. core #103 (merge 4dcbab9) adds `effect.condition.restrained` to core's registry tree: a `x0` Speed multiplier, Disadvantage on its own attack rolls and Dexterity saving throws, and attacked-side Advantage under its own source (`restrained.target`, as Prone does) so a Restrained attacker against a Restrained target rolls straight; six tests in `core/tests/condition_restrained.rs`, its row in `docs/PROGRESS.md`. The table pin moves to 4dcbab9 in the PR that closes this file. Known limit, upstream's code: two Restrained instances share one modifier source, so ending one lifts the Speed and Disadvantage while the other stays (fork `KNOWN-UPSTREAM-BUGS.md`); the box that brings the first second source (a net, Web, a grapple) owns it.

Named by Stas 2026-12-12 07:45Z in the thread "Map dependencies between milestones", answer 1 («Да») to «Вынуть Restrained из Крёстной и сделать его первым core PR, чтобы бестиарий стартовал сразу?». Priority from Stas 2026-12-11 20:42Z: SRD tier 1 (KR B9) is needed for v1.0.
