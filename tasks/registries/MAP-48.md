---
type: Task
id: MAP-48
title: "People: who a person is in worlds/wend/people/, titles join the person's names, Odda's Way Back turn, and the Rule 3 test"
pri: P1
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §5 A, §6.4 (titles), §6.5, §6.7 item 4 and §6.9 step 2 (decision 0116). Today each of the 8 `prose/npcs/*.md` mixes who a person is with what they want on one quest; Odda's is written twice and The Way Back's copy still gives her Fair in Wend's want (the wheat at the fair), on the quest that pays off the fair's debts. Wend packs repeat a person's `name` and `name_ru` the world record has, and the Mill keeps the title forms («староста», «мельник») apart from the person.

Done means:
- What lasts (who a person is, their voice, what they know or hide beyond one quest) moves to `worlds/wend/people/<id>.md`, once per person, only where `notes` is not enough. What belongs to one quest stays in that pack's `prose/npcs/<id>.md` as the person's turn, until MAP-50 moves it word for word into the quest's "People in this quest". A one-quest person (Snitt, Gritch) may have no `people/` file.
- Odda: "Wants", "Keeps the days" and "On the cards" stay word for word in Fair in Wend's turn (§7 q4). The Way Back gets a new short turn for her in its `prose/npcs/odda_vell.md`, in place of the stale copy. If AGT-165's Way Back half is scheduled before this row merges, the new turn goes in alone, ahead of the rest.
- Titles belong to the person (§7 q7): the Mill's title forms join `osric_hale`'s and `bertil_pell`'s `names` in `npcs.json`. MAP-38's reason for keeping them in the pack no longer holds: "the miller's apprentice" on a Wendford card now links to Bertil, and that link is true.
- Each pack's `npcs[]` loses `name`, `name_ru`, `person` and its title forms; the reader fills them from the record by `id`. `id`, `creatures` and the prose path stay until MAP-50. `notes` stays (§7 q5); Odda's and Fenn's say where their prose now is.
- The Narrator reads, for each person of the pack, `people/<id>.md` then the pack's turn, under one heading.
- `pack:check`: every `npcs[]` id has a record; §6.7 item 4, no sentence of a file under `people/` or `prose/npcs/` reaches a player prompt or a seat event (Rule 3).

Check: `pack:check` refuses a planted unknown id; the Rule 3 test builds each AI player's prompt and the human's helpers and replays a seat tape per pack, and finds no sentence of any brief or turn; the name matcher links «староста» and «мельник» to their person in every pack; the Narrator's pack text holds each sentence of today's briefs once, less The Way Back's stale want, plus the new turn: test, no model. Zoya's board check on the split and on Odda's Way Back turn: a person. No Vera read: no line a player sees changes, only which person a title links to. The new turn is read in play by AGT-165's Way Back half: a full run, no run bought for it.

Waits on: MAP-47 (same reader and `pack:check` files), except the Odda turn as above.

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §8, after Stas answered its §7 (10:05Z, all as recommended); rewritten the same day for §6 v2 and q7 (titles to the person, 10:40Z). Lands only after table #617 merges. P1 because the stale want reaches the Narrator on The Way Back, Cards become scenes' exit half. Price 22 to 32 USD (was 20 to 30: plus the titles into the record and their matcher test); Stas's review 0.5 to 0.75 h, most of it the new turn.

Where Odda's stale want is fixed: here, in today's pack file, not in MAP-50. MAP-50 is P2 and lands with or after the conversion, possibly after AGT-165's Way Back half; this row splits that very file anyway, and MAP-50 then moves the new turn into the quest with every other turn.
