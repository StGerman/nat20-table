---
type: Task
id: CHR-13
title: "Halfling, Dwarf, Orc and Goliath in core (own hero, design §7 E3)"
pri: P1
dest: Fork
size: M
state: done
---

Design `docs/design/creation-and-prologue-design.md` §7 E3 and §4.7. Core has two species: on fork `master` 8e7a26e `assets/registries/species/` holds `human.json` and `dragonborn.json` only (with `subspecies/dragonborn.black`, `.red`, `.white`). The clerk's book offers the nine SRD 5.2.1 species (§4.7), so four of the missing seven come here. The fork work per species, as §4.7 lists it: Halfling, Brave, Luck, Nimbleness (Naturally Stealthy is written on the sheet in words and does nothing, while Hide and Stealth are out, §2); Dwarf, Dwarven Toughness (1 hit point more at every level; `docs/PROGRESS.md` on 8e7a26e notes that species traits are only applied at level 1, and whether that limit bites here is not checked in this file; if it does, the change is CHR-14's, and until then the task closes with the per-level part noted in `docs/PROGRESS.md`), poison resistance, Stonecunning; Orc, Adrenaline Rush, Relentless Endurance; Goliath, one giant ancestry, Powerful Build (the design's words; the SRD gives the Goliath a choice of six ancestries, and which one, or all six, is not said in the design). The Darkvision of the Dwarf and the Orc is read only once ENG-54 lands.

Done: the four species as SRD 5.2.1 words them, in core's own registry tree on `master` (Rule 6): registry JSON over code, as `species/dragonborn.json` is; a test in `core/tests/` per trait; regenerated `assets/registries/.schemas`; their rows in the "Species" table of `docs/PROGRESS.md`; for the Goliath one giant ancestry closes the task, as the design sizes it, and the row's note names each ancestry left out; Dwarven Toughness's per-level part, if core's level 1 limit holds it back, is noted there too and does not hold the task open; `cargo test --locked` green; then the table pin moved in its own `table:` PR (Rule 5). Lowest layer: a test with no model. It feeds the design's exit row 1 (§7.1: every trade template builds at level 1 with every species), which also needs E2's templates.

## Status

done 2026-12-12: core #107 (merged): Halfling, Dwarf, Orc and Goliath (Hill Giant ancestry only). Words only: Brave, Nimbleness, Naturally Stealthy, Powerful Build; Dwarven Resilience has no Advantage against Poisoned; Stonecunning is narrated; Hill's Tumble and Relentless Endurance are used automatically. Proficiency Bonus uses rise at levels 5, 9, 13 and 17 since core #109. Earlier note: todo. Written 2026-12-12 on Stas's go (08:21Z, «Ok for all recommendation», ask 1: write the tasks for the hero's core half) in the thread "Plan the road to v1.0". Size M is the design's (§7 E3). Priority P1: own hero and prologue is Stas's priority 1 for v1.0 (2026-12-11 18:18Z, `docs/roadmap.md` "Order now"), and the design's exit row 1 needs it. Runs in the fork in parallel with the SRD bestiary, beside the cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно»). Waits on nothing named in the design.
