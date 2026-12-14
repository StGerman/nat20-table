---
type: Task
id: MON-24
title: "The other 10 Recharge monsters, Giant Spider's web as written"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

Done: the 10 Recharge monsters besides ENG-62's, landed or held. The Giant Spider's web is carried as its block writes it, with its own AC and HP, never dropped, or the Giant Spider stays with the Godmother (Zoya, design §16 item 1). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-14: core #141 merged, 2 of 10 landed (Hell Hound, Winter Wolf: breath as a Recharge 5-6 cone save action). Held (B7): Ape and Minotaur of Baphomet (Recharge on a weapon attack), Centaur Trooper (Trampling Charge), Doppelganger (Multiattack with an action, Shape-Shift, Read Thoughts), Giant Spider and Ettercap (web object with AC and HP; the web is never dropped, so the Giant Spider stays with the Godmother), Sea Hag (condition target filter, HP-threshold drop, aura, spellcasting), Ankheg (MON-22).

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 21, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-62, ENG-58, ENG-59; ENG-53 (done); and the blocks lane is serial, so it opens after the batch before it (MON-21, then MON-22, MON-23, MON-24). Size: Yan's, from the design's list; the design gives none.

Repriced 2026-12-13 (Yan): Multiattack and riders are in the kit (Ape, Centaur Trooper, Ettercap, Doppelganger, Hell Hound). 7 or 8 of the 10 recharge actions are save actions with no attack roll (Fire Breath, Cold Breath, Acid Spray, Web, Web Strand, Trampling Charge, Unsettling Visage, Death Glare; ENG-62 proves Recharge on one of Ape, Blink Dog or Minotaur of Baphomet, which have none), the part the kit lacks (ENG-57 Status); Sea Hag and Doppelganger carry spell save DCs the pilot test makes a block carry. Size M to L unless the save action lands in core before it. Waits on ENG-62, ENG-58, ENG-59, ENG-53; for the save action, on Stas's answer.

2026-12-13 (Stas's card 20:58Z, ENG-63): the save actions wait on ENG-63's save action part, which lands first; size stays M.
