# The spellbook, and the morning's spells: design

Status: accepted by Stas, 2026-12-27 (§9). Milestone: New trades («Новые ремёсла»). Decision: 0168. It unblocks CHR-31 (Evocation Savant). Rules quoted from SRD 5.2.1, Classes.

## 1. Summary

A Wizard's book holds more spells than she has ready. At each level she writes two spells into it and readies from it. In the morning, after a Long Rest, a caster may change what is ready.

The retelling: "We heard the ferryman was lying, so that night I readied Detect Thoughts instead of Shatter. It had been in my book since the last contract."

## 2. What is missing today

Checked in core (fork master b4fd08c3) and this repo:

| SRD rule | Today |
| --- | --- |
| The Wizard's book starts with six level 1 spells and gains two at each level | It holds exactly what she prepares: 4, 5, 6, 7 at levels 1 to 4 (`raise_spell_caps`, `systems/spells.rs`) |
| Ritual Adept: a Ritual in the book is cast unprepared | Built, and almost never seen: nothing is in the book that is not prepared |
| Evocation Savant (level 3): two Evocation spells into the book for free | Not built; it would change nothing |
| After a Long Rest a Cleric, Druid or Wizard changes any prepared spells, a Paladin or Ranger one | No way to do it. The class files say `long_rest`, and nothing reads it |

The last row touches five of the twelve trades, not the Wizard alone.

## 3. Rules (each a test could check)

| Rule | |
| --- | --- |
| B1 | The Wizard's book holds 6, 8, 10 and 12 spells of level 1 or higher at levels 1 to 4. The number is a table in the class file, beside `prepared_spells_per_level`. What a feat or a species grants is not in the book. |
| B2 | A Wizard's level asks first what goes into the book (`choice.spellbook`: six at level 1, two after), then what she readies (`choice.spells`), from the book. Every spell written is of a level she has slots for. |
| B3 | Evocation Savant asks at level 3 for two more spells (`choice.evocation_savant`): Evocation, level 2 or lower, not in the book. It is asked before `choice.spells`, so they can be readied at once. One more comes at each new level of slots, the first at level 5, outside tier 1. |
| B4 | A Ritual in the book is offered as a Ritual, prepared or not. Built (CHR-23); B1 makes it matter. |
| M1 | After a Long Rest a hero may change prepared spells: a Cleric, Druid or Wizard any number, a Paladin or Ranger one. A Wizard takes from her book, the others from their class's list, up to the level they have slots for. Spells always prepared stay, and so do cantrips, but for one of a Wizard's (SRD 5.2.1, Wizard, Cantrips; found in core #288). |
| M2 | Nobody is asked. The change stands open from the night's end until the party next travels or fights, and the hero opens it. |
| M3 | A hero who could not take the Long Rest (`not_rested`) changes nothing. |
| S1 | A saved hero, and a hero file without `choice.spellbook`, still loads: the book takes what they had prepared, then the file's `recommended`, then the first of the list, until it is full. |

## 4. What the player sees

- **At a level.** Two short questions where there was one, each with an answer already recommended, as today: "Two spells for your book", then "One of them to have ready". An Evoker at level 3 gets a third. Would Vera get through this alone? I think so, if the words say book and ready and never "prepared caster". She reads the lines before the table PR goes in.
- **In the morning.** One line among the hero's own actions: "Change the spells you have ready". It asks what to put away and what to take instead, the two steps a new level already uses, and again until the hero keeps the rest.
- **On the sheet.** Nothing new: a spell line already says whether it can be cast now (`SpellLine.prepared`), and the Wizard's unready spells will show.
- **The AI players** read one sentence at dawn that they may change spells, and use the same tool. No question waits on them.
- **At creation.** The clerk writes six spells into the book from the visit's entry and readies four of them. He asks nothing more.

Three things a player would type, and what answers them: "I open my book and work out what this letter says" (Comprehend Languages, a Ritual she has not readied, B4); "tomorrow I want Sleep instead" (M1 at dawn); "what else is in my book?" (the sheet).

## 5. Contract (Rule 1, additive)

- `prepare_spells{actor}`: as the actor itself, out of a fight, while M2 holds, which the sheet's `can_change_spells` says. It returns a `choice` shaped as a level-up's (`LevelUpChoice`) and marked `after_a_rest`, answered with `answer_level_up`. Refusals: `wrong_mode`, `level_up_open`, and one new reason, `not_after_a_rest`.
- `spells_prepared{actor}` (owner and DM) once it is done. Other players see nothing: what a companion has ready is on that companion's own sheet only (Rule 3).
- Keeping everything logs nothing and leaves the morning open. A fight that starts closes an open choice and changes nothing.
- While it is open, `travel` and `rest_night` answer `level_up_open`, as during a level-up.
- B1 to B3 need no wire change: a level's choices already carry any prompt.

## 6. Work

| PR | What | After |
| --- | --- | --- |
| 1, core (CHR-31) | B1 to B3 and the class account; `spellbook_per_level` in `wizard.json`; the subclass's prompt | |
| 2, core (ENG-101) | M1: `ReplaceSpells` offered on a Long Rest, any number or one | |
| 3, table (API-110) | The pin, S1, the clerk, the Russian words | 1, 2 |
| 4, studio (CHR-34) | The Wizard template's and Ilsa's `choice.spellbook`, and the lists the clerk picks from | 3 |
| 5, table (CHR-34) | The content lock, a one-line PR | 4 |
| 6, table (API-111) | `prepare_spells`: the contract, a fixture, the seat's line, the players' tool | 3 |

A hero file with a choice no prompt asks is refused today (`pregen.rs`), so nat20-studio cannot carry `choice.spellbook` before the table reads it. As its `CLAUDE.md` asks, PR 3 reads both forms (S1), then PR 4 lands, then the content lock moves.

## 7. Exit rows

| Row | Lowest layer |
| --- | --- |
| A level 1 to 4 Wizard's book holds 6, 8, 10, 12, and an Evoker's two more at level 3 | A test with no model (core) |
| A Ritual in the book and not prepared is offered as a Ritual and spends no slot | A test with no model (core) |
| After a night a Cleric changes two spells, a Ranger one and not a second, and nobody after the next leg | A fixture |
| Every saved roster in the fixtures and every hero in nat20-studio still loads | A test with no model (table) |
| An AI Wizard changes a spell at dawn at least once for a reason the story gave | Read in the next road run; not a gate |

## 8. Not here

- **Copying a found spell** into the book (2 hours and 50 GP for each spell level), and a lost or a second book: its own milestone after v1.0, `tasks/spells-from-scrolls/` (Stas, 2026-12-27).
- Memorize Spell (level 5) and later: outside tier 1.
- The Druid's known forms and the masteries, both changed on a Long Rest by the SRD: settled in `new-trades-design.md` (W2, M2).

## 9. Stas's answers

Three questions, asked in the project and answered on 2026-12-27, 07:13Z:

1. **Does the player fill the book, two spells at each level?** Yes, with a recommended answer. The other way, the table fills it and tells the player, saves one question a level and takes from the Wizard the one thing that is hers.
2. **Is the morning's change on request, never a question?** Yes. Asked at every dawn, it would stop a road of three nights three times for most of the party.
3. **Does copying from a scroll wait?** Yes, and it gets its own milestone after v1.0, not a place in the long tail, which gates v1.0. It needs scrolls to find or buy and two free hours in the story; the book works without it.
