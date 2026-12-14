---
type: Task
id: ENG-68
title: "Monster kit 3: the parts the held blocks lack"
pri: P1
dest: Fork
size: L
state: done
area: "2. Engine correctness (core)"
---

After MON-24, 26 blocks in the box are held under B7 because core lacks a part (MON-14 to MON-24 Status; Basilisk, Giant Frog and Mule are held in the seed for other reasons and stay out). Stas chose to build the whole third kit (decision card, 2026-12-14 07:10Z, «Третий набор целиком»).

Done: one core PR per part, each landing as JSON the held blocks it frees, every block checked against the SRD 5.2.1 text (`/mnt/project-files/dnd-wiki/wiki/monsters/<name>.md`). A block that needs more than one part lands with the last of them. The parts, in build order:

1. A fixed attack bonus (Violet Fungus).
2. A condition target filter for a save action, with "by this creature" (Elephant; Chuul and Sea Hag with later parts).
3. A melee weapon that can also be thrown (Bugbear Warrior's Light Hammer, Bugbear Stalker's Javelin, Vampire Familiar's Umbral Dagger).
4. Advantage against a creature the attacker grapples, and more damage against it (Bugbear Warrior, Bugbear Stalker, Mimic's Bite).
5. A Multiattack that includes an action, or swaps an attack for one (Giant Constrictor Snake, Chuul, Wight; Mummy and Doppelganger with later parts).
6. Recharge on an attack, and a Line area (Ape, Minotaur of Baphomet, Ankheg).
7. A hit that grants one more attack (Allosaurus).
8. A mark: the next attack roll against the target has Advantage (Worg).
9. Immunity to a creature's save action for 24 hours after a success (Mummy's Dreadful Glare, Sea Hag's Vile Appearance).
10. "Can't regain Hit Points" and a curse: the maximum does not come back on a Long Rest, drops every 24 hours, dust at 0 (Mummy).
11. An infernal wound: Hit Points lost at the start of each turn until healed, stanched with an action and a check, or a minute passes (Bearded Devil, with part 10's "can't regain").
12. An on-death trigger and burning (Magmin).
13. A target reduced to 0 by the attack stays Stable, Poisoned and Paralyzed (Vampire Familiar, with part 3).
14. A poison with a save every 24 hours that lowers the maximum (Death Dog).
15. Swallow (Giant Toad).
16. Smother: a grapple instead of damage, with damage at the start of each of the target's turns, one target at a time (Animated Rug of Smothering).
17. A web object with AC, Hit Points and damage immunities, Restrained until it is destroyed, and Reel (Giant Spider, Ettercap).
18. Trampling Charge: a move through creatures' spaces, each entered creature saving once (Centaur Trooper).
19. An aura at the start of a creature's turn, and a drop to 0 below a Hit Point threshold (Sea Hag, with parts 2 and 9).
20. Shape-Shift as a form that keeps the statistics, and Advantage in the first round of a combat (Doppelganger, Mimic's Adhesive in object form).

Left out, held under B7 with the reason: Shrieker Fungus (its Shriek changes no rule core has, ENG-63). Spellcasting and senses in these blocks are dropped by name with their box, as in the earlier batches.

In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, rows in `docs/PROGRESS.md`, `cargo test --locked` green; each core PR merges with a merge commit. The Giant Spider's web is also the Godmother's (`tasks/the-godmother/`): part 17 tells that thread when it lands.

Lowest layer (decision 0080): a test with no model (core); exit rows 2 and 3.

## Status

done 2026-12-14: the twenty parts landed in core #143 to #151 and #153 to #155 (core #152 fixed the breath tests that the parts broke), each merged into `master` with a merge commit; master is faca608. They freed 25 of the 26 held blocks: Violet Fungus, Elephant, Bugbear Warrior, Bugbear Stalker, Giant Constrictor Snake, Chuul, Wight, Ape, Minotaur of Baphomet, Ankheg, Allosaurus, Worg, Mummy, Bearded Devil, Magmin, Vampire Familiar, Death Dog, Giant Toad, Animated Rug of Smothering, Giant Spider, Ettercap, Centaur Trooper, Sea Hag, Doppelganger and Mimic. Shrieker Fungus stays held under B7. Pinned in the table by API-78.

Was todo. Filed 2026-12-14 on Stas's decision card (07:10Z, «Третий набор целиком»). Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: nothing open (MON-24 and API-71 done). Size L (the largest size the list has): 20 core PRs, each XS to M; the pin and the T3 floor are API-78.
