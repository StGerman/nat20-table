# 0108. A scene and a card stay two uses of shared records; no merge milestone

- **Status:** Proposed
- **Date:** 2026-11-28
- **Decided by:** Stas, to decide. Asked in the thread on 2026-11-28 («Я бы в целом хотел свести их к одной сущности»). He took "pictures now, full merge later": card pictures go in AGT-159. Lev Neiman proposed this record in `docs/design/scene-and-card-one-entity-design.md`.

## Context

Stas asked for scenes and cards to become one entity, after asking for card pictures to work the way place pictures do. The card pictures are in the registries milestone (AGT-159). This record is about the rest. Facts checked at main a4396ee:

- Already shared: the place record (MAP-39), the person record (MAP-38), the deed book (M13: a scene check or a fight's end writes a deed that a card reads, 0075), the engine's rolls (Rule 4), and, with AGT-159, the picture and its pick.
- Every one of the 50 cards is drawn while a scene is loaded: 19 in a place's scene (Wendford, Saltmouth, the Highsteads), 31 in the road scene. A card's fight plays on that scene's anchors. A scene is where the party is, and a card is a moment met there.
- Three differences are real mechanisms: free play against 2 or 3 written choices, a battlefield loaded or not, and opening by pack order against a draw with the DM's pick (0089). The chapter opener and the choices panel follow from them. A card's text is shown to players, while a scene's prose is DM only (Rule 3). Only scenes have session flags.
- What is left is naming: `npcs` and `cast`, `{"kind": "remember"}` and `{"do": "remember"}`.
- The scope litmus, five phrases Stas would type at the table: the merge itself answers 0 of 5 better than today. Two mechanisms that need no merge answer 2 of 5, each only with content written for it (design §5).

## Options

### A. One source format compiled into today's scene files and deck files
- Pro: no engine or contract change; a test with no model holds it byte for byte.
- Con: three formats instead of two; errors name generated files; the source is a union whose halves are each illegal in the other use; the player gains nothing.

### B. One schema and one loader; a scene is a moment with no choices
- Pro: one word in the files, the code and the prompt.
- Con: a breaking contract line; 14 scenes and 50 cards migrated; every scene and card fixture re-recorded; three full runs on one build (both packs all AI, then Stas), since 0101's waiver does not fit a change under every scene load and draw; the player gains nothing.

### C. No merge: the records are shared, plus one docs section (proposed)
The place, the people, the deeds and the pictures are shared already, or will be with AGT-159. `scenarios/README.md` gains a section, "A scene and its cards": what both share, the field names each uses, and the three real differences.
- Pro: no cost beyond what Stas has already taken; on the page a card and a scene read as one book.
- Con: Stas still edits two kinds of file.

### D. C, plus two mechanisms on today's formats, each brought in by content that needs it
D1: a card choice opens a scene (`open_scene`, additive, Rule 1). D2: an arrival card waits on the dock while the party plays the scene.
- Pro: each answers a phrase a player would type (the ford; "let's look round first"), and neither needs a merge.
- Con: D1 is empty without a written place; D2 changes AGT-80's order and blurs 0062's, and may need an engine change (design §15 question 7).

## Decision

Proposed: C now, with D1 and D2 as two backlog bullets, each tied to the content that brings it in. D1 goes with the first stock place a card sends the party to (registries design §9.8). D2 waits for the first run in which the human asks to look around before deciding an arrival card. C beats A and B because neither changes anything a player sees, and B would cost a milestone and three full runs to show the same page.

## Consequences

- No milestone folder, no rows and no contract change until Stas says otherwise.
- If he takes the docs section: one `table:` docs PR to `scenarios/README.md`; Stas reads it as an author.
- If he takes D1 or D2: Yan adds a backlog bullet for each, with its trigger. D1's design starts from design §7 rules 5 and 6, and D2's from rule 7 and question 7.
- If he takes B instead: design §10.2 is the scope, and this record is rewritten to B before any rows.
- AGT-159 is not changed by this record.

## Revisit when

- A content milestone needs a card choice that leads into a place (D1), or a run shows the human asking to look around before deciding an arrival card (D2).
- Stas, writing content after AGT-159 and the docs section, still finds he is keeping two things in step: then A, the generator, is the cheapest next step, before B.

## Sources

- `docs/design/scene-and-card-one-entity-design.md` §2, §5, §9, §10.
- `docs/design/registries-and-picture-book-design.md` §5.1, §9.8; `tasks/registries/AGT-159.md`.
- Decisions 0043, 0062, 0075, 0083, 0089, 0101; AGT-80 and AGT-100 (`game/src/table/loop.ts`).
