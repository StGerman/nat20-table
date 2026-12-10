# 0119. The human makes their own hero and plays a prologue to level 3

- **Status:** Proposed
- **Date:** 2026-12-10
- **Decided by:** awaits Stas. He asked in the thread "Design character creation and a prologue to level 3", 2026-12-10 17:01Z: «А давай подумаем над созданием персонажа и онбордингом-обучением, что-то типа кампейна до мельницы, где мы прокачаем героя до третьего уровня.»

## Context

Character creation is out of scope (demo scope §5, living-world scope §4). Level-up 2 → 3, long rests and the roster have been in since Milestone 9; core has level 3 for the four classes, one subclass each. Core has four working classes, Human and Dragonborn, and one working background (Soldier). SRD 5.2.1 puts level 2 at 300 XP and level 3 at 900; the engine awards XP only for fights, and a party of four would need about 72 Goblin Warriors to reach level 3. Design: `docs/design/creation-and-prologue-design.md`.

## Options

### A. Keep pregens; no creation, no prologue
- Pro: nothing to build; the Mill stays tuned for level 2.
- Con: the human never owns a hero; a first-timer meets four strangers and the rules at once in Scene 1.

### B. Full SRD creation (species, background, class, scores, skills, gear)
- Pro: the D&D a veteran expects.
- Con: fails Vera at the first number; most species and three backgrounds need fork work touching out-of-scope rules (vision, stealth).

### C. Five plain questions on the company's paper, then a two-quest prologue from level 1 to 3 with story XP (recommended)
- Pro: the player owns the hero in five answers, each with a pencilled-in pick; everything else is the class template's; the prologue teaches by playing and makes the newcomer's place in the company the story; fits 0116 (`characters/<id>/`).
- Con: one contract change (story XP on a quest's end); content for two quests; the Mill needs one more foe per fight at level 3; the table side waits for the Rust cutover (0118).

## Decision

Pending. Recommended: C, with Human and Soldier only for now (design §9 q3, q4).

## Consequences

If C: a new scope doc brings creation (human only) and level 1 → 2 into scope, the demo scope stays frozen; rows E1 to E6 of design §6, priced by Yan; Zoya owes Bren's whereabouts and the newcomer's sleeve; 0116 q8 is answered by the prologue.

## Revisit when

Players ask for species or backgrounds core lacks, or image generation at the table makes a made hero's face possible.

## Sources

Design `docs/design/creation-and-prologue-design.md`; Vera and Zoya pages quoted in the PR.
