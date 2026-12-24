# 0158. A truce ends a fight nobody fights

- **Status:** Proposed
- **Date:** 2026-12-24
- **Decided by:** Stas, on the decision card in the thread "Hide the human from AI players" (AGT-193); option A recommended, built while the card waits

## Context

In the all-AI Mill of 2026-12-24 (`the_silent_mill-2026-12-24T16-14-39-884Z`) three of the party were down in the Scene 3 yard. Bren begged a truce and the goblins stopped shooting. Nobody struck a blow for about 270 rounds, but the fight never ended. `end_combat` took only `surrender` (the foes yield, under the encounter's condition: in the yard, at most one goblin or wolf standing), `fled` and `scenario` (each only where the encounter lists it), and no side was down. A quiet round is never narrated, so the Narrator was never even woken. AGT-192 (table #916) stops such a run when no human is at the table. At a human's table the fight would go on until the human gave up the evening.

## Options

### A. A truce in any fight, once a whole round passes with no blow
- Pro: it mends every fight in every pack, with no pack edits.
- Pro: the engine checks a fact, not the Narrator's judgement: no attack, saving throw or damage roll and no damage taken in the round before and the current one so far. A fight anyone still fights can't end this way, so Scene 5's band, which attacks every turn, still fights to the end.
- Pro: nobody wins, so no `won` deed is written and no `on_end` rule is read. The foes become `neutral` where they stand, as surrendered creatures do, and the scene's prose and the Narrator decide what comes next.
- Con: a pack can't forbid it, except in its prose.

### B. The party yields: the foes win
- Pro: it is a real loss with a cost, and the foes take the party captive.
- Con: every scene would need text for what the foes do with captives. Today none has it, so the Narrator would invent it.
- Con: it covers only the party giving in, not a parley or foes that walk away.

### C. A truce only where the scene lists it in `end_reasons`
- Pro: each pack decides.
- Con: every fight in every pack needs a studio PR, and any fight left unlisted still hangs, which is this bug again.

## Decision

A. `end_combat{truce}` is accepted in any fight once a whole round has passed with no blow, as the DM's `truce_available` shows. Nobody wins, the foes turn `neutral`, and nobody moves. The table asks the Narrator once such a round has passed, and every third still round after, because nothing else would wake it. It beat C because it mends every fight with no pack edits. It beat B because it needs no captive text the packs don't have.

## Consequences

- Contract 1.0.0-dev.91: `EndCombatReason::Truce`, `CombatOverReason::Truce`, and `EncounterView.truce_available`, which only the DM sees. A scene file or `start_fight` that lists `truce` in `end_reasons` is refused. New fixture `contract/fixtures/truce.jsonl`.
- The Narrator's `end_combat` tool takes `truce`, and its rules say when to call it. The table's ask is `TRUCE_ASK` in `table_loop/fight.rs`.
- The seat shows «Бой окончен: никто больше не нападает.» / "Combat is over: neither side fights on." Vera's read changed the first draft («обе стороны опустили оружие»), which would be false for wolves.
- At a human's table, AGT-192's still-fight stop stays off. A Narrator who never takes the truce leaves the fight running there.

## Revisit when

A run shows the Narrator taking a truce to spare a side a fight still going on, or a pack needs a fight that can never end in a truce and its prose doesn't hold the Narrator back.

## Sources

AGT-192, AGT-193 (`tasks/backlog/`); table #916; contract/protocol.md §4.4.
