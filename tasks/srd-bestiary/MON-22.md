---
type: Task
id: MON-22
title: "The other 11 grapplers"
pri: P1
dest: Fork
size: M
state: done
area: "3. Monsters (E2, E3)"
---

Done: the 11 rule-bound grapplers besides Giant Crab and Constrictor Snake (among them Crocodile, whose Restrained starts and ends with its grapple, and Bugbear Stalker, whose Abduct is dropped with G3), landed or held. Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-14: core #139 merged, 3 of 11 landed (Crocodile, Giant Scorpion, Grick). Held (B7): Ankheg, Bugbear Stalker, Bugbear Warrior (Advantage against a creature the attacker grapples), Mimic (the same, plus damage against a grappled target, Disadvantage on escape, Adhesive, Shape-Shift), Giant Constrictor Snake and Chuul (a Multiattack that includes an action; Chuul also a condition target filter), Giant Toad (Swallow), Animated Rug of Smothering (smother mechanics). The 11 are the seed rows with escape DCs less Giant Crab, Constrictor Snake and Giant Frog.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 19, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-58; ENG-53 (done); and the blocks lane is serial, so it opens after the batch before it (MON-21, then MON-22, MON-23, MON-24). Size: Yan's, from the design's list; the design gives none.

Repriced 2026-12-13 (Yan): the kit now gives what is not the grapple (named Multiattack for Giant Constrictor Snake, Grick, Bugbear Stalker, Giant Scorpion, Chuul; riders with a save and a size limit for the grab itself, which ENG-58 binds to its escape DC). Still lacking: Swallow on Giant Toad (likely held with engulf), Mimic's Shape-Shift and Adhesive (Object Form Only), Ankheg's Acid Spray (a save action; it is also a Recharge monster), Chuul's Paralyzing Tentacles (Paralyzed, no row) and Sense Magic. Size stays M. Waits on ENG-58 and ENG-53.

2026-12-13 (Stas's card 20:58Z, ENG-63): Ankheg's Acid Spray waits on ENG-63's save action; Swallow, Shape-Shift, Adhesive and Paralyzed are not in ENG-63 and stay as above.
