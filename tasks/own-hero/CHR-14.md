---
type: Task
id: CHR-14
title: "Elf, Gnome and Tiefling in core, with lineage spells (own hero, design §7 E4)"
pri: P1
dest: Fork
size: L
state: todo
---

Design `docs/design/creation-and-prologue-design.md` §7 E4 and §4.7. Core has two species: on fork `master` 8e7a26e `assets/registries/species/` holds `human.json` and `dragonborn.json` only. The fork work per species, as §4.7 lists it: Elf, lineage spells, Fey Ancestry, Keen Senses, Trance; Gnome, Gnomish Cunning, lineage spells; Tiefling, legacy spells, resistance. All three have Darkvision, read only once ENG-54 lands. `docs/roadmap.md` "SRD tier 1" lists racial lineage spells among this box's rules; which of those spells core already has is not checked in this file.

Done: the three species as SRD 5.2.1 words them, in core's own registry tree on `master` (Rule 6): registry JSON over code; a test in `core/tests/` per trait and per lineage; regenerated `assets/registries/.schemas`; their rows in the "Species" table of `docs/PROGRESS.md`; `cargo test --locked` green; then the table pin moved in its own `table:` PR (Rule 5). Lowest layer: a test with no model. It feeds the design's exit row 1 (§7.1).

## Status

todo. Written 2026-12-12 on Stas's go (08:21Z, «Ok for all recommendation», ask 1: write the tasks for the hero's core half) in the thread "Plan the road to v1.0". The design sizes E4 "M to L"; L is set so the size does not understate it. Priority P1: own hero and prologue is Stas's priority 1 for v1.0 (2026-12-11 18:18Z, `docs/roadmap.md` "Order now"), and the design's exit row 1 needs it. Runs in the fork in parallel with the SRD bestiary, beside the cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно»). Waits on nothing named in the design.
