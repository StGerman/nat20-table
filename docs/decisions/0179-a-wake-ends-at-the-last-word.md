# 0179. A wake ends at the agent's last word

- **Status:** Proposed
- **Date:** 2026-12-30
- **Decided by:** Stas asked to drop the empty last call (project chat, 2026-12-30: "давай 1 и 2 и toon"); Claude chose how, on the counts below

## Context

After every tool call the loop asks the model again. Decision 0053 ends some wakes at `narrate`, and left out `table_turn` and `scene_open`, because the Narrator sometimes goes on after narrating. In Stas's Mills of 2026-12-26 and 2026-12-28 all 74 table turns ended with a call that wrote nothing. In 54 of them it came right after the narration; in the others the Narrator first loaded a scene, asked the human, narrated again, moved or gave something, or ended the adventure. Nothing ever followed a loaded scene, a question or the adventure's end. A companion's turn in a fight always ended with such a call too, though the table lets nothing act after `end_turn`. A line in the prompt had not stopped it (AGT-137).

## Options

### A. End the wake at every narration to the table
- Pro: no word from the model needed.
- Con: a fourth of the turns would lose their load, question or move.

### B. End it at a narration unless the Narrator says `more` is coming
- Pro: the usual turn is one call shorter; the others go on. Works in the runtime that phones already have: the table says what a call settles as.
- Con: a Narrator that forgets `more` loses that call until its next wake.

### C. Keep the call and make it cheaper
- Pro: nothing can be lost.
- Con: the player still waits for it.

## Decision

B. `narrate` takes an optional `more`. Without it, a narration to the table ends a `table_turn` and a `scene_open`; one to a single character never does. `ask_human`, `load_scene` and `end_adventure` end a `table_turn` once the rest of their response has run, and `end_turn` a companion's `combat_turn`. `road` and `pick`, which already settled at `narrate`, also stop there. This amends 0053, whose rule for the other wakes stands.

## Consequences

About 8% of a game's cost and 1.5 to 3.5 s a turn, by the two games' records. The prompt asks for the call that must follow in the same response as the narration, which saves another call when the Narrator does it.

## Revisit when

A live game shows a turn that breaks off after a narration, such as a scene that was told as left and never loaded.

## Sources

`tasks/continuous-improvement/AGT-213.md`; decision 0053; AGT-137, AGT-149.
