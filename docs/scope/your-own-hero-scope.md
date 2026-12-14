# Your own hero and the prologue («Свой герой»): scope

Status: Proposed. Written by Yan on Stas's go of 2026-12-14 21:01Z («Запускай "Свой герой" и пролог до 3-го уровня, вместе с сумкой и листом героя (CON-58/59) - но пожалуйста жди ревью от Copilot минимум 1 прогон»), on main a8fae04. Accepted when Stas writes `/lgtm` and this PR merges; the rows in `tasks/own-hero/` ride in the same PR. Design: `docs/design/creation-and-prologue-design.md`; decisions 0119, 0121 (Accepted by Stas 2026-12-14 21:18Z, card "Yes, start code now"). No number.

## 1. Goal

The player makes their own hero in the clerk's arrivals book, plays three short stops to Wendford green at level 2, and the Mill's end brings level 3.

## 2. In

Design §2's table: creation in, for the human's hero; level 1 to 2 in (2 to 3 since M9); vision and Darkvision in (design §5); four species of our own. The first build ships ten species: the nine of SRD 5.2.1 (core, CHR-13, CHR-14, done) and the goblin (CHR-17). The kobold, hobgoblin and satyr (E13, CHR-18) and their peoples (E14, MAP-63) come next in this milestone, after the exit pair, as design §7 allows. The bag and the sheet's things, CON-58 and CON-59, on Stas's word.

## 3. Out

Hide and Stealth (words on the sheet only); the drawn face, E16 (CON-91, backlog, P2); API-69 and AGT-171 (backlog); Blindsight, Truesight, magical darkness; a made or risen people; the Dragonborn ancestries core lacks (`docs/roadmap.md`, "SRD tier 1").

## 4. Exit criterion

Design §7.1, with the lowest layer of each (decision 0080). Row 8 is the pair (0043): the all-AI half first, Stas's half only after it passed, on the same build.

| # | Row (short; full text design §7.1) | Lowest layer | Row |
| --- | --- | --- | --- |
| 1 | Every template builds at level 1 with every species and levels to 3 on `recommended` | no model (engine) | CHR-16 |
| 2 | Story XP logs `xp_awarded` and opens the level-up; the Narrator cannot set it | no model (contract fixture) | API-79 |
| 3 | For each trade the party at Scene 1 is four, the other three trades in it | no model (table) | CON-92 |
| 4 | Every answer has its line in both languages and genders; no "Sign." while a field is empty; strike and fixed words hold | no model (table data, form check) | CON-90, CON-89 |
| 5 | In Darkness no Darkvision attacks as Blinded; a lit Torch ends it | no model (core, then contract fixture) | ENG-54 done, API-80 |
| 6 | The three stops end at level 2, no `travel` on the bridge road | live run, smaller (`play:scene`) | MAP-58 |
| 7 | The model's clerk keeps his voice rules on own words | live run, smaller (the visit alone) | CON-90 |
| 8 | A made hero plays the prologue and the Mill in one sitting; rolls cited; no contradiction of the entry | full run (the pair) | all |
| 9 | A first-timer makes a hero and reaches the green alone | a person (Vera, then a friend) | CON-88 |
| 10 | Every legal build stands; illegal picks fall back; the two limits; "Carries" equals the inventory | no model (generated picks) | AGT-183, CON-89 |
| 11 | On fixed entries the build follows the book; at most two questions, no rules word | live run, smaller (visit and build) | AGT-183 |

Rows 1 and 10 count ten species at the pair and thirteen when CHR-18 lands; that needs no new pair.

## 5. Scope litmus

Design §8: nine of ten phrases get better; "I hide behind the crates" does not (Hide is out).

## 6. Gaps in the design, for the rows to answer

1. Where a species overlay loads: main has no `content/registries/` (CHR-17).
2. How the all-AI half makes its hero (row 8): an AI player on offered answers, or a fixed entry.
3. Which pack holds the three stops, and where the templates live (MAP-58, CHR-16).
4. Who writes the book page's words now N22 is dropped: the seat or the app (CON-90, CON-88, CON-58).

## 7. Rows

18 in `tasks/own-hero/` (API-79, API-80, CHR-16 to CHR-18, CON-88 to CON-90, CON-92, AGT-182, AGT-183, MAP-57 to MAP-63), CON-58 and CON-59 moved in, CON-91 to the backlog. The core half (CHR-13 to CHR-15, ENG-54, ENG-55) is done and pinned.

## 8. Plan

Every PR waits for one Copilot round, answered, before auto-merge (Stas, 21:01Z).

- **Lane A**, contract: API-79, then API-80.
- **Lane B**, data: CHR-16 and CHR-17 in parallel.
- **Lane C**, table and app: CON-92 (after CHR-16), CON-90 (after AGT-182), AGT-183, CON-89, CON-88 (app); beside it CON-58, then CON-59 (app).
- **Lane D**, content with Zoya and Vera: MAP-57 and AGT-182 first; MAP-59, MAP-58, MAP-60; MAP-61 after CHR-17; MAP-62 after API-80.
- **Second build**, after the pair: CHR-18, MAP-63.

Critical path: AGT-182 (Vera's third pass, Zoya, Stas reads) → CON-90 → AGT-183 → CON-89 → CON-88 → small runs (rows 6, 7, 11) → AI half → Stas's half → row 9.

Price: 21 PRs (19 in nat20-table with this one, 2 in nat20-app: CON-88, CON-59), 23 to 25 with run fixes; against M11's 27. Thread work 35 to 65 h in four lanes, Copilot rounds 4 to 11 h of it. Stas: 0.5 h this scope, 1 h the clerk's lines, 0.6 h three small-run reports, 0.3 h the bag on the iPhone, 3 to 3.5 h his half of the pair (visit, prologue, Mill), 0.5 h row 9: 6 to 6.5 h, against M11's 1.09 h at the table. Calendar 6 to 10 days from this merge to the pair.

Risks: the lines' reads loop (+1 to 2 days on the critical path); a failed human half (+3.5 h of Stas and a day); a darker Mill shifts the fights (a failed AI half: a day, no Stas hours). If the range is too long, cut MAP-61 and the goblin to the second build: nine species first.

## 9. Waiting on Stas

1. `/lgtm` on this scope, which lands the rows.
2. ~~0119 and 0121~~: accepted by Stas, 2026-12-14 21:18Z ("Yes, start code now"); code starts on the rows.
3. Row 8: Stas's half in one sitting (3 to 3.5 h), or prologue and Mill on two evenings from the saved party.
4. `CLAUDE.md` Scope still lists creation, level-up and vision as out; design §2 owes it one line pointing here (the thread's edit, in this PR).
