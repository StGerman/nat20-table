---
type: Task
id: DAT-10
title: "Spells: level 1, narrated"
pri: P1
dest: Fork
size: S
state: done
---

The narrated spells of level 1 core lacks, on ENG-55's shell.

Done: as DAT-7, each with its own words and, if it lasts, its named effect (N1 to N3).

Lowest layer (decision 0080): a test with no model (core); exit row 2.

## Status

done 2026-12-25: core #259 (one PR for DAT-10 and DAT-11), pinned by this task's table PR. Eight told spells: Comprehend Languages, Create or Destroy Water, Detect Evil and Good, Disguise Self, Identify, Illusory Script, Purify Food and Drink, Silent Image. Mask of Many Faces and Misty Visions came with them. A spell that takes a minute to cast is refused in a fight.

Disguise Self and Silent Image also carry the Warlock invocations Mask of Many Faces and Misty Visions (CHR-22). The PR that lands them adds both (the spell at will, without a slot) to `choice.warlock.eldritch_invocations` and takes them out of the dropped clause in `classes/warlock.test.json`. Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 25, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-9, ENG-83.
