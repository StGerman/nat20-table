---
type: Task
id: DAT-11
title: "Spells: level 2, narrated"
pri: P1
dest: Fork
size: S
state: done
---

The narrated spells of level 2 core lacks.

Done: as DAT-10, for level 2; the last batch reports "landed n, held m" against the 141 seed rows (S3).

Lowest layer (decision 0080): a test with no model (core); exit row 2.

## Status

done 2026-12-25: core #259 (one PR for DAT-10 and DAT-11), pinned by this task's table PR. Sixteen spells; Alter Self, Enthrall, Zone of Truth, the probe of Detect Thoughts and Continual Flame have what rules core can give them, the rest are told.

Of the 141 seed rows: landed 120, held 21. Held for Wings: Entangle, Fog Cloud, Grease, Gust of Wind, Levitate, Moonbeam, Silence, Spike Growth, Web. For Summons: Find Familiar, Find Steed, Flaming Sphere, Floating Disk, Spiritual Weapon. For the long tail: Enlarge/Reduce, Goodberry, Phantasmal Force. For the Godmother: Dissonant Whispers, Sanctuary (Suggestion landed with ENG-93, core #262). For climb and jump: Jump, Spider Climb.

Alter Self is also one of the Draconic Sorcerer's level 3 spells (CHR-21). The PR that lands it adds it to `subclasses/sorcerer/draconic_sorcery.json` and takes it out of the dropped clause in `classes/sorcerer.test.json`.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 26, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-10.
