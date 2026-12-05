---
type: Task
id: MAP-48
title: "One brief per person: who they are in worlds/wend/people/, each quest's turn in its pack"
pri: P1
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §5 A, §6.4 to §6.7 and §6.9 items 2 and 4, PR 2 (decision 0116). Today each of the 8 `prose/npcs/*.md` mixes who a person is with what they want on one quest; Odda's is written twice and The Way Back's copy still gives her Fair in Wend's want (the wheat at the fair), on the quest that comes after the fair. Wend packs also repeat a person's `name` and `name_ru` the world record has.

Done means:
- What lasts (who, voice, what they know or hide beyond one quest) moves to `worlds/wend/people/<id>.md`, once per person, only where `notes` is not enough (§6.5). What belongs to one quest stays in that pack's `prose/npcs/<id>.md` as the person's turn (§6.6). A one-pack person (Snitt, Gritch) may have no `people/` file.
- Odda: "Wants", "Keeps the days" and "On the cards" stay word for word in Fair in Wend's turn (§7 q4); The Way Back gets a new short turn for her in place of the stale copy.
- Each pack's `npcs[]` keeps `id`, its own title forms and its `creatures`; `name`, `name_ru` and `person` go (§6.7), and the reader fills the name from the record by `id`. `notes` stays (§7 q5); Odda's and Fenn's say where their prose now is.
- The Narrator reads, for each person in the pack, `people/<id>.md` then the pack's turn, under one heading.
- `pack:check` item 2: every `npcs[]` id has a record. Item 4: no file under `people/` or `prose/npcs/` reaches a player prompt or a seat event (Rule 3).

Check: item 2 refuses a planted pack; item 4 as a test that builds each AI player's prompt and the human's helpers and replays a seat tape per pack, and finds no sentence of any brief or turn; the Narrator's pack text holds each sentence of today's briefs once, less The Way Back's stale want, plus the new turn: test, no model. Zoya's board check on the split and on Odda's Way Back turn: a person. No Vera read: no line a player sees changes. The new turn is read in play by AGT-165's Way Back half: a full run, no run bought for it.

On MAP-47 (same reader and `pack:check` files).

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §8, after Stas answered its §7 (10:05Z, all as recommended). Lands only after table #617 merges. P1 because the stale want reaches the Narrator on The Way Back, Cards become scenes' exit half. Price 20 to 30 USD (8 briefs split by moves, one new turn, a reader heading, one test, Zoya's read); Stas's review 0.5 to 0.75 h, most of it the new turn.
