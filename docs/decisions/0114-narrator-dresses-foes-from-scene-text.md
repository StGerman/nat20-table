# 0114. The Narrator dresses a scene's nameless foes from the scene's text, as worn items in the engine

- **Status:** Proposed
- **Date:** 2026-12-04
- **Decided by:** Stas (thread, 2026-12-04): clothing is an item; the Narrator dresses foes by the scene's recommendations; a scene stays text. Accepted on merge.

## Context

In a live fight on terra (run `scene-2026-12-04T20-26-51-097Z`) the Narrator named four identical Goblin Warriors by where they stood, 30 times in 37 lines, while the human's lists called them «гоблин 1» to «гоблин 4». Three rounds of prompt rules had each moved a repeat instead of removing it. SRD 5.2.1 gives a stat block its Gear, assumes clothes without listing them, and lets the GM add gear. Core equips the Gear and has empty wearable slots apart from armour. Protocol §4.10 (decision 0035) says what a creature carries is authored, never named by the DM. Stas ruled out a look field on a creature and things added to a scene's creatures without his word.

## Options

### A. The Narrator dresses a foe through the engine, by a line of the scene's prose
- Pro: the scene stays text and easy to write; the piece is recorded, so prose, the seat's lists and Dina's check share one name; no change to AC or the stat block.
- Con: a new DM command (contract); pieces differ from run to run, so a plate matches only as far as the scene's line and the picture's prompt share a pool.

### B. Text only: the Narrator invents the piece and remembers it
- Pro: no contract change.
- Con: the seat still says «гоблин 3»; nothing recorded; relies on the model's memory through a long fight.

### C. The scene's author assigns each piece in the scene file
- Pro: repeatable; matches a plate exactly.
- Con: a new field and a hand-written list in every scene.

### D. A look field on the creature
- Con: ruled out by Stas.

## Decision

A. The scene says in words what its nameless creatures wear; the Narrator puts one piece on each with `dress`, the engine records it as a worn item with no effect and no value, and the piece becomes the creature's name at the table. In each fight wake the Narrator is shown what every foe has then.

## Consequences

- Amends 0035's clause on what a creature carries: coin and goods stay authored; a worn piece with no effect and no value is the Narrator's to give, by the scene's text.
- Contract: `dress`, `dressed` (additive, Rule 1). Design and PR list: `docs/design/foe-clothing-design.md`.
- Where the scene's text names a pool, the pieces come from it; where it names none, the Narrator dresses a foe in whatever makes sense for the scene (Stas, 2026-12-04). Either way: a clothing slot, no effect, no value.

## Revisit when

A live fight still names a foe by place after PR 3 of the design, or dressed pieces contradict a scene's plate often enough that Stas asks for fixed assignments (option C).

## Sources

`docs/design/foe-clothing-design.md`; table #597; thread of 2026-12-04; SRD 5.2.1 "Parts of a Stat Block" (Gear).
