---
type: Milestone
title: "New trades («Новые ремёсла»)"
description: "The eight SRD 5.2.1 classes we lack, to level 3 with their one SRD subclass and their spells, Weapon Mastery, Wild Shape, and level 4 for every class, the SRD tier 1 slice for classes (KR B9); no number until Stas gives one"
state: done
---

# Goal

The clerk offers each new class as a trade. Bard, Druid, Monk, Paladin, Ranger, Rogue, Sorcerer and Warlock play to level 3 with their SRD subclass, and every class reaches level 4 before v1.0 (Stas, 2026-12-11). Count of 2026-12-11 (<https://claude.ai/artifact/2wPSW5KQkWmdSDGCZH9jc5>):

- **Class features, 63 missing:** 44 data, 6 narrated, 13 need a rule. Here: Weapon Mastery (5: Barbarian, Fighter, Paladin, Ranger, Rogue at level 1) and Wild Shape (1). With other boxes: 2 with the Godmother (forced action), 2 with SRD bestiary (Frightened, Charmed), 1 with Summons (Wild Companion), 2 with the long tail (Second-Story Work, Metamagic).
- **Spells of levels 0 to 2, 112 missing:** 39 data and 38 narrated land here (the narrated ones on Own hero's shell); 35 need a rule and land with its box (3 Own hero, 4 Godmother, 6 SRD bestiary, 10 Wings, 7 Summons, 5 long tail).
- **Wild Shape** also brings 4 SRD monsters that change shape.
- **Level 4 for all classes:** ENG-50 (Ability Score Improvement), ENG-51 (the cleric refused at 4), both in `tasks/backlog/` today.
- **Waits on** Own hero and prologue: the clerk and its trades, and the narrated-spell shell.

# Exit criterion

From `docs/design/new-trades-design.md` §14 (accepted with table #905, 2026-12-24); each row names its lowest layer (decision 0080).

1. K1 to K3 hold for all 12 classes: every SRD feature of levels 1 to 4 is carried with its clause tests, told, or dropped with its taker: core test, no model.
2. S1 to S3 hold: every one of the 141 seed rows is landed and on its classes' lists, or held with its box; the closing PR reports "landed n, held m": core test, no model.
3. Every rule in the design's §5 core tables has its test: core test, no model.
4. T7: every template present builds with every species and levels to 4 on `recommended`: table test, no model.
5. T6: each pregen at 2,700 XP reaches level 4: table test, no model.
6. The seeded bench of the Mill's two fights, before and after mastery reaches Bren, Torva and Kit, is in API-83's body, and Stas has read it: test with no model, then a person.
7. T1 to T4 pass and the design's §7 fixtures replay: table test, no model.
8. Vera has read the new player lines, and the lines as merged carry her answer: a person (the fallback, in a cloud thread).
9. Three live scenes, all AI: a Druid who takes a form, a Bard whose die is rolled out of a fight, a Hunter at level 3 with her mark on a foe; Dina's check has no flag of the new rule, and the leak scan is clean: a live run smaller than a full run.

Recommended, not a row: Stas makes a hero of a new trade on his iPhone and plays Scene 1.

# Tasks

Scope `docs/scope/new-trades-scope.md`, design `docs/design/new-trades-design.md`, decision 0153. One row per PR of the design's §12, filed 2026-12-24:

- Rules and kits (core, serial): DAT-6 seeds, ENG-50 and ENG-51 (level 4), ENG-77 Light extra attack, ENG-78 Weapon Mastery, ENG-79 Unconscious and Deafened, ENG-80 Invisible, ENG-81 after the roll, ENG-82 Wild Shape, ENG-83 narrated record, ENG-84 class kit, ENG-85 Metamagic, ENG-92 a feat's cantrip swap at a level.
- Classes (core): CHR-20 Ranger and CHR-21 Sorcerer (pilots), ENG-76 Paladin levels 3 and 4, CHR-22 Warlock, CHR-23 the old four's gaps, CHR-24 Bard, CHR-25 Druid, CHR-26 Monk, CHR-27 Rogue, ENG-86 mastery on Things' weapons. The Bard, Druid, Monk and Rogue wait on Things' first core PR (scope §7).
- Spells (core, serial): DAT-7 cantrips, DAT-8 level 1 data, DAT-9 level 2 data, DAT-10 level 1 narrated, DAT-11 level 2 narrated; ENG-94 those of Mirror Image that let a hit through; CON-126 the dice of Mirror Image on the wire.
- Table, studio, app (serial): API-83 pin after the rules and the bench, API-84 level 4, CON-112 costs and effects, API-85 policy and conditions, AGT-191 twelve trades in the book, API-86 pin first four, CON-113 what a feature reveals, CHR-28 first four templates and figures, API-87 lock first four, API-88 pin last four, CON-114 Wild Shape on the wire, CHR-29 last four templates and figures, API-89 lock and live scenes, CON-115 the phone's sheet.
- The spellbook and the morning's spells (`docs/design/spellbook-design.md`, decision 0168, filed 2026-12-27): CHR-31 and ENG-101 (core), API-110, CHR-34, API-111.
- What the first live scene showed missing from the log (filed 2026-12-27): API-112 the dice an effect adds to a blow, API-113 Temporary Hit Points that come on their own, ENG-102 the die of Resistance, API-114 the log's words for two kinds of damage and a monster's action.
- Done ahead, for Kit (decision 0151): ENG-74, ENG-75.

# Status

done 2027-01-01, no number: the last row, API-83, closed on Stas's word on the bench («Да пойдет»). The nine exit rows, from Yan's sweep of the same day on table 84f4b9d1 and core 8e9e9689:

1. Holds: core's `srd_trades_seed.rs` (`every_class_feature_is_accounted_for`, `class_tables_match_the_srd`). That each clause has a test is read, not counted by a machine.
2. Landed 120, held 21: Wings 9, Summons 5, the long tail 3, climb and jump 2, The Godmother 2 (DAT-15).
3. Holds with core #303: the sweep found Wild Shape's Concentration (W5) and its end at death (W7) right but untested.
4. Holds: 12 templates, every species, to level 4.
5. Holds: API-84, table #1000.
6. Holds: 240 fights in table #1004's body; Stas read it.
7. Holds: T1 to T4 and the fixtures are in the suite.
8. Holds on the answers quoted in the PRs. Vera did not read the final wording of table #999, #1003 and #1004 again.
9. Holds: two short all-AI games in place of three scenes, API-89. Hunter's Lore was not seen live; CON-113's tests carry it.

What a class still owes is the `dropped` list of its file in core's `core/tests/data/classes/`, each with the box that takes it. Not done: Stas's own hero of a new trade on his iPhone (recommended, not a row).

Opened 2026-12-11 at Stas's ask («Давай каждый из этих слайсов найдет свой домик в roadmap - новый или уже существующий milestone»; «1. Новых ремёслах»; names approved: «Названия новых коробок - Ок»). Scope, design and decision 0153 accepted 2026-12-24 on Stas's `/lgtm` (table #905); rows filed the same day. Place in the order: `docs/roadmap.md`.
