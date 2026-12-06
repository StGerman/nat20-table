---
type: Task
id: API-68
title: "A fact a scene lets a player earn without a roll writes the deed its sentence names"
pri: P2
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

The bible's Consequence 5 now has one exception (amendment A, Stas, 2026-12-06, story-factory thread): a fact a scene lets a player earn without a roll (asked straight, called out, a door forced) is named in the scene's sentence with the deed it stands for; the DM `remember`s it under that sentence, and every later reader takes it as that deed, as if the check had passed. Today `remember` keeps free text in the DM's memory (`game/src/table/state.ts`), nothing sets a flag or a deed from it, and the engine reads only its own flags: in the Mill, a call down the stair or a forced river door does not set `boss_warned`, so the cellar's extra goblin never comes, and the loan heard from Bertil without the Insight roll does not set `knows_miller_debt`. Done means a text scene can list, in its header, the deeds a sentence lets the DM write without a roll; `remember` naming one of them writes it through the engine, and only those; a later scene and the engine read it like the check's deed; `pack:check` fails on a sentence that names a deed the header does not list. Contract first (Rule 1) if the command changes. First users: the story-factory drafts of `s1_village_green` (`knows_miller_debt`), `s2_mill_road` and `s4_captured_goblin` (`boss_warned`).

## Status

Opened with the bible amendment (table PR on branch `table/zoya-bible-earned-without-a-roll`). Not started.
