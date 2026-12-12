---
type: Task
id: ENG-54
title: "Vision by the SRD as written in core: light, Obscured, Blinded, Darkvision (own hero, design §7 E11, its core PR)"
pri: P1
dest: Fork
size: L
state: done
---

Design `docs/design/creation-and-prologue-design.md` §5 and §7 E11. Core has no vision (§5): Darkvision is data nothing reads, there are no light levels, and Blinded has no effect. On fork `master` 8e7a26e `assets/registries/effects/conditions/` has no Blinded; `docs/PROGRESS.md` notes that Darkvision is not implemented on Dragonborn and on the Mill's monsters, "Blinded and Deafened have no condition effects yet" on Lesser Restoration, and "since vision is not implemented" on Dodge; no Torch, Lamp, Lantern or Oil item is in `assets/registries/`.

This task is E11's core PR only. E11 is "L (2 PRs)": core, then contract and engine (Rules 6 and 1); the second PR (a scene's light in its header and in the state, on the wire) is not written yet.

Done, as §5 words it from SRD 5.2.1 "Vision and Light" and "Blinded": light levels on a place (Bright Light, Dim Light, Darkness); Torch, Lamp, Lantern and Oil with their radius; Dim Light Lightly Obscured (Disadvantage on Perception checks that rely on sight); Darkness Heavily Obscured, where a creature trying to see is Blinded (attacks against it have Advantage, its own have Disadvantage); Darkvision reads Dim as Bright and Darkness as Dim within its range; two blind sides cancel; the class packs' lights in the builds. Not in it (§5): Hide and Stealth, Blindsight, Tremorsense beyond the dwarf's Stonecunning, Truesight, magical darkness. Invisible is not in it either: §5 does not name it (see the milestone's Status). In core's own registry tree on `master` (Rule 6): registry JSON over code; a test in `core/tests/` per clause; regenerated `assets/registries/.schemas`; its rows in `docs/PROGRESS.md`; `cargo test --locked` green; then the table pin moved in its own `table:` PR (Rule 5). Lowest layer: a test with no model, the core half of the design's exit row 5 (§7.1: in Darkness a creature without Darkvision attacks as Blinded and one with it does not; a lit Torch ends it within its radius).

## Status

done 2026-12-12 (the core PR): core #108 (merged): an ambient light on the engine (Bright, Dim, Darkness; saved) raised by the light a creature carries; Unseen Attackers and Targets both ways, so two blind sides cancel; Dim Light gives Disadvantage on Perception and -5 passive; Blinded; Darkvision on species and monsters; Torch, Lamp, Hooded Lantern, Oil; the Fighter's and Barbarian's packs carry 10 Torches and 2 Oil, the Cleric's a Lamp. Gaps in core's PROGRESS.md: one light for the whole engine (no walls, no shadows), Perception judged where the creature stands. The table still never sets the ambient light: a scene's light is E11's table PR. Earlier note: todo. Written 2026-12-12 on Stas's go (08:21Z, «Ok for all recommendation», ask 1: write the tasks for the hero's core half) in the thread "Plan the road to v1.0". Size: the design gives L for E11's two PRs together and no size for the core PR alone; L is kept. Priority P1: own hero and prologue is Stas's priority 1 for v1.0 (2026-12-11 18:18Z, `docs/roadmap.md` "Order now"), and the design's exit row 5 needs it. Runs in the fork in parallel with the SRD bestiary, beside the cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно»). Waits on nothing named in the design; E11's contract and engine PR waits on this one.
