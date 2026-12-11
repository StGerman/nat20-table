# 0109. Cards become scenes: a draw loads a scene whose question stays open until its decision

- **Status:** Accepted (table #536 merged 2026-12-03, "Stas accepts it on merge"); its generated deck files, the exit rows that compare against them and the own move it keeps at the decision superseded in part by [0124](0124-drawn-scenes-without-a-deck.md) on its acceptance
- **Date:** 2026-11-28
- **Decided by:** Stas, in the thread, 2026-11-28 20:20Z. Every card becomes a scene, and the deck stays only as the Narrator's draw. The conversion blocks new cards, not new scenes («Новым сюжетным контентом я имею ввиду, блок на написание новых карточек»; «Но мы можем писать сцены кстати»). Lev Neiman proposed the shape below in `docs/design/cards-become-scenes-design.md`, with Zoya's amendment folded in. Stas accepts it on merge.

## Context

Stas's decision: free play in a scene is the freedom of action that two weeks of M12 runs did not deliver. A card that never enters the engine is a defect. Of the card, only the Narrator's random draw by zone is worth keeping. Facts checked at main a4396ee:

- **Cards and where they stand.** 50 cards: 22 road, 11 night, 17 arrival. 19 play in a place's scene and 31 in the road scene at `river_road`. A card's fight plays on the loaded scene's anchors.
- **Typed effects.** The choices carry typed effects: `remember` 177, `check` 40, `cargo` 29, `delay` 28, `fight` 11, `add_card` 11, `pay` 7, `gain` 4, `exhaustion` 3, `share_purse` 2. Every amount is an author's (guardrail 1).
- **Later cards read the choices' deeds.** The bridge's `crossed_millbeck`, `toll_men_fought` and `paid_the_toll`, and `rufus_offer`'s `told_odda_of_rufus`, are read by `the_fair_gate`, `bridge_again` and Wendford's and the Highsteads' cards. A free act that reaches a choice's effect without its deed breaks them (Zoya's board check).
- **What blocks free play today.** The engine refuses only `travel`, `rest_night`, `pass_time` and `scout` while a card waits. The game loop is what asks the card before free play (AGT-80).
- **Who decides.** The vote asks the human first (0062). The Narrator picks a fight first (0089). Saved rosters hold deck state by card id.
- **The stake.** The stake design (M20, Proposed) is written against cards. Until it is redone for scenes, an outcome no written choice foresaw is told and not kept.

## Options

### A. A draw loads a scene; its question stays open until its decision; the written choices are the decision (proposed)

Free play may learn and prepare, never settle. An act that would settle puts the decision. A fight with the scene's people settles it on that fight's branch. The ask is told in the opening, and the panel carries the question and the choices. Each scene's problem block says what the world does if nobody acts.
- Pro: free play before any choice, and a battlefield at the place with the scene's people standing in it. Every written outcome keeps its deeds, so the road's pay-offs survive. The vote order (0062) survives. The deck's file format and validator do not change, because deck files are generated from scenes. Saved rosters still read.
- Con: an additive contract version (`put_decision`, `DeckState.drawn`, `DecisionOpen`). 89 generated scene files. 50 problem blocks to write. An evening gets longer. A free act no choice foresaw is not kept until the stake is redone.

### B. A draw loads a scene with no panel; the Narrator runs a written choice from the party's words

- Pro: no menu at any point.
- Con: the vote and the human's word first are lost. Every coin and cargo move hangs on the Narrator's reading of words. Vera loses her handrail.

### C. The drawn entry joins the loaded scene, with no new load

- Pro: the smallest code change.
- Con: it is still a card. Nothing new enters the engine, which is the defect Stas named.

### D. No conversion; the records stay shared (the first draft)

- Con: rejected by Stas, 2026-11-28 20:20Z.

## Decision

Proposed: A. B drops the vote and C keeps the card, so A beats both. Without Zoya's amendment, A would trade three later cards' pay-offs for free play. With it, it does not.

## Consequences

- **What may be written now.** New cards are blocked until the deck is generated (design §15, PR 2). New scenes are written to design §3, and can be drawn once PR 1 lands.
- **Contract, additive:**
  - `put_decision`, `DeckState.drawn`, `scene_loaded.drawn` (DM only), reject reason `DecisionOpen`, the widened `CardPending`;
  - the scout looks at the draw;
  - a fight with a drawn scene's people settles its decision on that fight's branch;
  - protocol §4, and fixture `drawn_scene.jsonl`.
- **Older decisions and rows.**
  - 0062 holds at the decision.
  - 0089's pick rule is reworded for scenes.
  - AGT-80's "a card is asked before anything else" ends for drawn scenes, and so does AGT-100's held scene.
  - 0083's own move stays at the decision until the stake is redone for scenes.
- **The judge** gains `settled_in_narration`, reported and not gating.
- **«Камень A» (table #417)** is rewritten as drawn scenes before it is built.
- **Exit and rows.** Exit is on 0043's pair (*Fair in Wend* all AI, then Stas on *The Way Back*), after a timed small run. 0101's waiver does not apply. Rows come from Yan once Stas accepts the design, in `tasks/cards-become-scenes/`.

## Revisit when

- The timed small run (design §12, row 9) shows one leg, one night and one arrival taking more than a third of 120 minutes.
- The trace of that run shows most free acts writing no deed, or `settled_in_narration` flags. Then the stake moves forward.
- Most decisions in that run are put by a forced proposal rather than by the world acting. That means the problem blocks' deadlines are not being told.

## Sources

- `docs/design/cards-become-scenes-design.md` §2, §3, §5 to §8, §12, §15 to §17.
- Decisions 0043, 0061, 0062, 0083, 0089, 0101; AGT-80, AGT-100; `docs/design/stake-before-the-roll.md`.
