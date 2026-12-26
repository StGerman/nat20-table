---
type: Task
id: DAT-8
title: "Spells: level 1, data"
pri: P1
dest: Fork
size: M
state: done
---

The data spells of level 1 core lacks.

Done: as DAT-7, for level 1 data spells.

Lowest layer (decision 0080): a test with no model (core); exit row 2.

## Status

done 2026-12-25: core #257, pinned by this task's table PR. Choices made for the player: Chromatic Orb leaps to the nearest enemy. Burning Hands had dealt 4d6 from a level 1 slot; it deals the SRD's 3d6 now, so the fixtures with it were re-recorded. Every creature may break the vines of Ensnaring Strike; the table offers it only while the vines hold somebody.

Mage Armor also carries the Warlock invocation Armor of Shadows (CHR-22). The PR that lands it adds `feat.warlock.invocation.armor_of_shadows` (Mage Armor on herself at will, without a slot) to `choice.warlock.eldritch_invocations` and takes it out of the dropped clause in `classes/warlock.test.json`. Chromatic Orb is also one of the Draconic Sorcerer's level 3 spells (CHR-21). The PR that lands it adds it to `subclasses/sorcerer/draconic_sorcery.json` and takes it out of the dropped clause in `classes/sorcerer.test.json`.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 23, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-7 (the spell batches are serial).
