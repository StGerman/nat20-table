---
type: Task
id: API-67
title: "A fight the party loses writes a loss deed"
pri: P2
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

The bible's Consequence 4 now says a total party loss ends the quest, never the world: the engine writes a loss deed on the fight's lost end, and the next quest there reads it as a cause (Stas, 2026-12-06, story-factory thread). Today a fight's `on_end` has two kinds, `surrender` and `won`, and when the whole party is down the table only ends the adventure (`tools.ts`, `endAdventure`), so nothing is written and the next quest opens as if the party never fell. Done means a scene's `on_end` takes `when: lost` with a `remember`, the engine writes it when the party is down at the fight's end, and a run that ends that way shows the deed in the world. First users: the Mill's two fights (`mill_lost`, in the story-factory drafts of `s3_mill_yard` and `s5_mill_cellar`). Contract first (Rule 1): the new `on_end` kind, a fixture, a CHANGELOG line. A reader of `mill_lost` in another quest is Zoya's board row, not part of this task.

## Status

Opened with the bible amendment (table PR on branch `table/zoya-bible-loss-deed`). Not started.

Shape under review (2026-12-12): Proposed decision 0135 (table #721) puts the loss deed in a header key of its own, `on_loss`, beside `on_end` and not inside its list, and closes the pack in that world (`closed_by`, `pack_closed`). Do not build `when: lost` from this file before 0135 is accepted or dropped; this task's "Done means" is rewritten then.
