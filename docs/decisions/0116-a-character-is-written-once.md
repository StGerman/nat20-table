# 0116. A character is written once

- **Status:** Proposed
- **Date:** 2026-12-05
- **Decided by:** Stas, 2026-12-05 (thread "Rethink how characters are stored": 10:05Z six answers as recommended; 10:30Z three inputs; 10:40Z q7 to q9); accepted on merge

## Context

A character is spread over fourteen places (`docs/design/characters-design.md` §2). The split between typed data for the engine and prose for the Narrator and AI players already follows decision 0115's line. What hurts is copies: the party and its cards three times, one per pack, already drifted; Odda's brief twice, drifted; faces in two folders; a `portrait` field nothing reads.

## Options

### A. Kill the copies, keep the formats
- Pro: party and cards move into the world once; one brief per person; one face folder; no contract or engine change.
- Con: a person stays two files (record and brief).

### B. One text file per character, generated JSON
- Pro: one file per character, the shape of a text scene.
- Con: a generator and stale check for data that is mostly typed anyway; player-visible and DM-only text in one file.

### C. One typed record with voice, wants, knows as fields
- Con: schema the engine never reads, against agents over determinism. Rejected.

## Decision

A, with all six answers as recommended (design §7), reshaped by Stas's three inputs of 10:30Z (design §6 v2): a character is anyone's and lives in `characters/<id>/` (build, header, card, face); who sits is the table's; the world is the pack (`worlds/wend/`); the quest is the unit of story (`worlds/wend/quests/<id>.md`: header, brief, each person's turn). Titles belong to the person (q7). How a stranger joins the company is decided later (q8). The deck's companion notes become stances in MAP-43 (q9). Characters have a copy problem, not a format problem; the move goes in three steps so each file moves once.

## Consequences

`pregens/`, the packs' `party[]` records, `cards/` and `prose/npcs/` go; `scenarios/` goes with the last quest, moved with the cards-become-scenes conversion. `pack:check` keeps briefs and quests out of player views, and lists deeds written and never read. Rows by Yan.

## Revisit when

Authors write many people by hand, or a second world arrives.

## Sources

`docs/design/characters-design.md`; decision 0115 (table #599); MAP-38 (table #525).
