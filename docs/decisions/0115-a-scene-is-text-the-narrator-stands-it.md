# 0115. A scene is text, and the Narrator stands it; only what another scene or the engine reads later stays data

- **Status:** Proposed
- **Date:** 2026-12-04
- **Decided by:** Stas (thread, 2026-12-04): a scene stays text only, the Narrator fits the scene to the situation, and of the two ways offered the Narrator stands the scene itself; the card migration takes this format; 22:46Z, yes to the design's six questions (design §9). Accepted on merge.

## Context

A scene is written three times today: prose, a scene file and a skeleton entry. The 14 scene files hold 1,621 lines of JSON; the Mill yard alone is 252. Decision 0109 turns the 50 cards into scenes and generates 89 engine scene files from hand-written base scenes; none of its rows is built. The Narrator already stands the Wend packs' road fights with `place_creature` and `start_fight`, but that fight has no surprise, no surrender and no deed, and a placed person has no `npc`. The yard's two deeds are read by Wendford cards, a picture and the people registry.

## Options

### A. A text header, and a generator writes the scene file
- Pro: repeatable; the load check stays; no contract change.
- Con: the header grows into the scene file by another name (handles, points, conditions); the scene cannot fit a situation nobody wrote.

### B. The Narrator stands the scene from its text; a short header holds only what is read later
- Pro: a scene is one file of prose; a place needs no base scene; the Narrator can fit the scene to what the party did; the migration's 47 problem blocks become text.
- Con: two contract additions; counts, places and a fight's terms can differ between runs; the load check shrinks to ids; surprise is the Narrator's to name, held to a roll only by its prompt.

### C. Today's files, kept
- Pro: nothing to build; fully repeatable.
- Con: 50 more scenes to write this way; Stas asked for text.

## Decision

B. Text holds everything that lives and ends inside the scene: who stands where, how a fight starts and ends, what can be tried. Data holds only what the engine or another scene reads later: the place, the people, the deeds a fight's end or a check writes, and, for a drawn scene, its draw and its decision's choices. The Narrator places the creatures and sends a fight's terms before Initiative; the engine rolls, holds the terms and writes every deed on the outcome it ruled (Zoya's rule, design §3.5).

## Consequences

- Amends 0109: the base scene of a place is its place record, not a hand-written file; "plus its people" is the Narrator's placement, guarded for the people the header names; the `problem` block is text, keyed by choice and deed id. §3 rule 3 stands: every deed is the engine's. `draw` and `decision` stay typed.
- Amends 0035 and protocol §4.4's decision D4: the Narrator's own fight may carry surprise, a surrender condition and early ends, named by the Narrator before Initiative.
- Contract (additive, Rule 1): `place_creature.npc`, and the terms and `on_end` on `start_fight`. Design, exit rows and PR list: `docs/design/text-scenes-design.md`.
- The Mill's model-free replay is not touched until the Mill converts; the proof runs on a copy of the yard.

## Revisit when

The proof's ten openings or three fights of the text yard fail their rows (design §6), or Dina finds a surprise named with no roll behind it in an exit run: then option A for the part that failed.

## Sources

`docs/design/text-scenes-design.md`; `docs/design/cards-become-scenes-design.md`; `contract/protocol.md` §4.4, §4.10, §4.13; thread of 2026-12-04.
