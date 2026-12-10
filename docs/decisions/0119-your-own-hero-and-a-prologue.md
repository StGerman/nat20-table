# 0119. The human makes their own hero and plays a prologue to the Mill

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

### C. Six plain questions in a clerk's arrivals book, then a three-stop prologue from Saltmouth Firth to Wendford green, level 1 to 2, with story XP (recommended)
- Pro: the player owns the hero in six answers, each with a pencilled-in pick (ten species lines, four trades, twelve origins, or own words); everything else is the class template's; the hero starts alone and meets the company by the roles it lacks, so the Mill always gets a balanced four at the level it was written for; fits 0116 (`characters/<id>/`).
- Con: three core PRs (seven species, two feats) and our own goblin, the one exception to "SRD is the world"; one contract change (story XP on a quest's end); content for three stops, a lore clause and lines in the Mill; Darkvision and Naturally Stealthy stay words while vision and Stealth are out; the table side waits for the Rust cutover (0118).

## Decision

Pending. Recommended: C. Stas, 2026-12-10 17:29Z, in the thread: every main species and the goblin, a batch of origins, the hero alone first and companions by missing role, story XP at a quest's end, silhouettes before portraits, design only for now. The design's §8 holds what is still open.

## Consequences

If C: a new scope doc brings creation and level 1 → 2 into scope, the demo scope stays frozen; rows E1 to E10 of design §6, priced by Yan; the lore gains "until this autumn"; 0116 q8 (how a stranger joins the Undersigned) is answered by the prologue.

## Revisit when

Players ask for species or backgrounds core lacks, or image generation at the table makes a made hero's face possible.

## Sources

Design `docs/design/creation-and-prologue-design.md`; Vera and Zoya pages quoted in the PR.
