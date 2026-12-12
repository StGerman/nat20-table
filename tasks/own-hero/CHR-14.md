---
type: Task
id: CHR-14
title: "Elf, Gnome and Tiefling in core, with lineage spells (own hero, design §7 E4)"
pri: P1
dest: Fork
size: L
state: done
---

Design `docs/design/creation-and-prologue-design.md` §7 E4 and §4.7. Core has two species: on fork `master` 8e7a26e `assets/registries/species/` holds `human.json` and `dragonborn.json` only. The fork work per species, as §4.7 lists it: Elf, lineage spells, Fey Ancestry, Keen Senses, Trance; Gnome, Gnomish Cunning, lineage spells; Tiefling, legacy spells, resistance. All three have Darkvision, read only once ENG-54 lands. Core's `assets/registries/spells/` on 8e7a26e lacks most of the lineage and legacy spells; of their cantrips it has only Fire Bolt and Poison Spray. This file does not list them: the SRD's Elven Lineage, Gnomish Lineage and Fiendish Legacy traits and the Tiefling's Otherworldly Presence (Thaumaturgy) are the list, and the core PR's description says, spell by spell, which it adds with a payload, which go through ENG-55's shell, and which it leaves out with a note in `docs/PROGRESS.md`. `docs/PROGRESS.md` there notes on Dragonborn that species traits are only applied at level 1, and the SRD gives lineage spells at character levels 3 and 5; granting a species trait at a later level is part of this task (the thread's call, not the design's; the hero reaches level 3).

Done: the three species as SRD 5.2.1 words them, a spell left out with its note in `docs/PROGRESS.md` not holding the task open, in core's own registry tree on `master` (Rule 6): registry JSON over code; a test in `core/tests/` per trait and per lineage; regenerated `assets/registries/.schemas`; their rows in the "Species" table of `docs/PROGRESS.md`; `cargo test --locked` green; then the table pin moved in its own `table:` PR (Rule 5). Lowest layer: a test with no model. It feeds the design's exit row 1 (§7.1).

## Status

done 2026-12-12: core #109 (merged): Elf, Gnome and Tiefling with their lineages; species traits now also come at levels 3, 5, 9, 13 and 17. Spell by spell in core #109's description: Chill Touch and Faerie Fire with payloads; Dancing Lights, Darkness, Detect Magic, Druidcraft, Minor Illusion, Pass without Trace, Ray of Enfeeblement and Speak with Animals narrated; casting a species spell with a slot, the High Elf's cantrip swap, the Rock Gnome's devices and the Tiefling's Small size left out. Earlier note: todo. Written 2026-12-12 on Stas's go (08:21Z, «Ok for all recommendation», ask 1: write the tasks for the hero's core half) in the thread "Plan the road to v1.0". The design sizes E4 "M to L"; L is set so the size does not understate it. Priority P1: own hero and prologue is Stas's priority 1 for v1.0 (2026-12-11 18:18Z, `docs/roadmap.md` "Order now"), and the design's exit row 1 needs it. Runs in the fork in parallel with the SRD bestiary, beside the cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно»). Waits on ENG-55 for every spell of these species that has no mechanical payload (core refuses to load such an action today). The traits with no spell wait on nothing.
