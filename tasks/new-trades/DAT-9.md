---
type: Task
id: DAT-9
title: "Spells: level 2, data"
pri: P1
dest: Fork
size: M
state: done
---

The data spells of level 2 core lacks.

Done: as DAT-7, for level 2 data spells.

Lowest layer (decision 0080): a test with no model (core); exit row 2.

## Status

done 2026-12-25: core #258, pinned by this task's table PR. Simplified: Calm Emotions makes one choice for the whole sphere, Enhance Ability names one ability for all its creatures, Prayer of Healing is refused in a fight, and Heat Metal and Magic Weapon end when the item is let go. Draconic Sorcery prepares Dragon's Breath. The dice of Mirror Image are not on the wire yet (CON-126).

Dragon's Breath is also one of the Draconic Sorcerer's level 3 spells (CHR-21). The PR that lands it adds it to `subclasses/sorcerer/draconic_sorcery.json` and takes it out of the dropped clause in `classes/sorcerer.test.json`.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 24, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-8.
