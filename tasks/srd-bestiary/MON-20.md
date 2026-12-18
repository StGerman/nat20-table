---
type: Task
id: MON-20
title: "Data blocks of CR 3"
pri: P1
dest: Fork
size: S
state: done
area: "3. Monsters (E2, E3)"
---

The data-only SRD 5.2.1 monsters of CR 3 are not in core.

Done: every data block of CR 3 in the seed (DAT-5) landed or held with a reason, less the pilot's (MON-13) and Goblin Minion (already on `master`, its seed row only). The eight bands together are 81 blocks; the scope's count by CR for all 108 (0: 18, 1/8: 10, 1/4: 18, 1/2: 14, 1: 13, 2: 18, 3: 11, 4: 6) bounds this band from above. Senses and speeds other than walking are dropped by name with their box (B4). Each block passes B1 to B7 (design §5): only JSON, one account file `core/tests/data/monsters/<id>.test.json` per block, one test file `core/tests/srd_bestiary_<batch>.rs`, a Monsters row in `docs/PROGRESS.md` per block; every SRD entry carried or dropped by name with its box; a block that cannot be made honestly is held with a reason in a PR of its own (B7). A batch is split after its fifth Changes recommended verdict (Stas, 2026-12-12).

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

2026-12-18: Basilisk (with Petrified), held in the seed until now, landed in core #159 at Stas's ask (2026-12-18), pinned by this PR (MON-14's note).

done 2026-12-14: core #133 merged, 4 of 7 written (Ankylosaurus, Knight, Owlbear, Warrior Veteran). Parry dropped as none (Bandit Captain's word; the Noble uses long-tail, one word still to pick). Held (B7): Bearded Devil (ENG-63 brought Magic Resistance, but core still has no "can't regain Hit Points" and no infernal wound), Vampire Familiar (no thrown attack, no reduced-to-0 trigger), Wight (Life Drain is a save action that drains the maximum; core drains only on an attack rider; no Multiattack swap). Both were planned on ENG-63's parts (note of 2026-12-13 below); once ENG-63 landed they still lacked the parts named here, so they went back to a B7 hold.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 17, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57; the batches are serial among themselves in CR order. Size: Yan's, from the design's list; the design gives none. One row per batch PR, not one row for all bands: each batch merges on its own and its row closes with it.

Repriced 2026-12-13 (Yan): 7 blocks to write (Ankylosaurus, Bearded Devil, Knight, Owlbear, Vampire Familiar, Warrior Veteran, Wight); Basilisk held, Bugbear Stalker and Giant Scorpion MON-22's, Doppelganger, Hell Hound, Minotaur of Baphomet and Winter Wolf MON-24's, Mummy and Swarm of Crawling Claws MON-23's. The kit covers Multiattack, riders with a size limit (Ankylosaurus) and Parry as on Bandit Captain (Knight, Warrior Veteran). Lacks: the infernal wound check DC and Magic Resistance (Bearded Devil), a save action draining Hit Point maximum (Wight), and likely Vampire Familiar's Vampiric Connection and Deathless Agility. Size stays S (3 likely gaps, held or carried). Waits on MON-19.

2026-12-13 (Stas's card 20:58Z, ENG-63): Bearded Devil (carried DC, Magic Resistance) and Wight (save action, drain) wait on ENG-63's parts, not B7; Vampire Familiar's Vampiric Connection is not in ENG-63: dropped by name or held.
