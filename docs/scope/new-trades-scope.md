# New trades («Новые ремёсла»): scope

Status: Proposed. Drafted 2026-12-24 on main 9192f4c at Stas's ask (2026-12-24, project chat: «потом "Новые ремёсла"… А можем делать паралельно?»); accepted when Stas writes `/lgtm` and this PR merges. The system design is Lev's, `docs/design/new-trades-design.md`, in the same PR. No number (decision 0085).
Inputs: `tasks/new-trades/milestone.md` (table #710); `docs/roadmap.md`, section "SRD tier 1"; `tasks/backlog/ENG-50.md`, `tasks/backlog/ENG-51.md`; `tasks/new-trades/ENG-74.md` to `ENG-76.md`; the per-item list of 2026-12-11 and its recount for this box, `srd-coverage/new-trades-spells-2026-12-24.csv`, both in the project's shared files (not in this repo); fork `StGerman/nat20` `master` at 94782d6 (upstream merged through cb9473d); the SRD 5.2.1 class and spell pages.

Runs in parallel with Things («Вещи», `tasks/things/`), which drafts its own scope and design at the same time. The two boxes agreed (2026-12-24) who writes which registry files and how their core PRs and pin moves take turns: §7.

## Stas's answers (2026-12-24)

Stas answered §9 in the thread, 16:39Z: question 2 (Invisible) yes; 3 (Metamagic) yes; 4 (Hide stays out) yes, and Hide and Stealth gets a milestone of its own in the roadmap (`tasks/hide-and-stealth/`, same PR); 5 (Weapon Mastery for the company, with the bench) yes. Question 1 he asked back: does the book need all eight, when a Warlock looks much like a Wizard and a Paladin like a Fighter, and can it be made smaller? On the card that followed (16:43Z) he picked «12 классов, рисунки по облику»: all twelve trades stay a choice in the book, and figures are drawn by look. Paladin shares the Fighter's figures, Sorcerer and Warlock the Wizard's, Ranger and Rogue one new look in leathers, and Bard, Druid and Monk get a look each: four new looks, 104 figures, not 208 (design rule H0). Where the sections below still ask these questions, this section wins.

## 1. Goal

A made hero can follow any of the SRD 5.2.1's twelve classes, and every class plays to level 4 by the SRD's rules, with its SRD subclass at 3 and its spells of levels 0 to 2 that need no rule outside this box.

## 2. Where the count stands

Recounted on `master` 94782d6. The milestone file's "eight classes we lack" is out of date: Paladin levels 1 and 2 landed for Kit (core #178, #179), and upstream's Warlock came in with the sync of 2026-12-12.

**Classes.**

| Class | In core | Owed to level 4 |
|---|---|---|
| Barbarian, Fighter | levels 1 to 3, Berserker, Champion | Weapon Mastery (1); Ability Score Improvement (4) |
| Cleric | levels 1 to 3, Life Domain | Divine Order: Thaumaturge (1); Channel Divinity: Turn Undead (2); Ability Score Improvement (4), which refuses the cleric pregen today (ENG-51) |
| Wizard | levels 1 to 3 in part, Evoker | Ritual Adept, Arcane Recovery (1); Scholar (2); Ability Score Improvement (4) |
| Paladin | levels 1 and 2 (ENG-74, ENG-75) | Weapon Mastery (1); Blessed Warrior (2); level 3 and the Oath of Devotion (ENG-76); Ability Score Improvement (4) |
| Warlock | upstream's: Pact Magic slots and a few spells; the Fiend Patron is an empty file | Eldritch Invocations (1), Magical Cunning (2), Fiend Patron (3), Ability Score Improvement (4); its cantrip count is already wrong at level 4 (core 2, the SRD 3) |
| Bard, Druid, Monk, Ranger, Rogue, Sorcerer | nothing | everything, levels 1 to 4, with College of Lore, Circle of the Land, Warrior of the Open Hand, Hunter, Thief, Draconic Sorcery |

**Level 4** for every class: the Ability Score Improvement, which `level_up` cannot ask today (ENG-50); the Monk's Slow Fall; the Druid's six forms up to CR 1/2. No shipped run reaches 2,700 XP yet, so level 4 is checked by the engine and by the hero test, not at a table.

**Spells of levels 0 to 2.** The SRD has 141; core has 45. Of the 96 missing:

| | Spells |
|---|---|
| Data: the engine resolves them with rules it has | 41 (Light and Darkvision since the own hero's vision; 5 more, Animal Friendship, Calm Emotions, Charm Person, Color Spray and Ensnaring Strike, were rule-bound on 2026-12-11 and became data when the SRD bestiary landed Charmed, Frightened, Blinded and Restrained) |
| Narrated: the engine records the cast, the Narrator tells it (ENG-55's shell) | 29 |
| Need a condition Stas gave this box on 2026-12-12 (Unconscious, Deafened): Sleep, Blindness/Deafness | 2 |
| Need Invisible (§9 question 2): Invisibility, See Invisibility | 2 |
| Wait on other boxes: Wings 9 (Entangle, Fog Cloud, Grease, Gust of Wind, Levitate, Moonbeam, Silence, Spike Growth, Web), Summons 5 (Find Familiar, Find Steed, Flaming Sphere, Floating Disk, Spiritual Weapon), the Godmother's forced action 3 (Dissonant Whispers, Sanctuary, Suggestion), climb and jump 2 (Jump, Spider Climb), the long tail 3 (Enlarge/Reduce, Goodberry, Phantasmal Force) | 22 |

So this box lands 72 of the 96 (74 with Invisible), and 117 or 119 of the 141.

**Class features that need a rule** (13 on 2026-12-11): Weapon Mastery (5 classes) and Wild Shape land here; Turn Undead, the Fiend's Charm and the oath's Protection from Evil and Good became data with the bestiary's conditions; Wild Companion waits on Summons, Second-Story Work on climb and jump; Metamagic is in the long tail (§9 question 3); Command's and Suggestion's obeying waits on the Godmother's forced action (the Paladin's, Sorcerer's and Warlock's subclass spells cast them, narrated as Command is today).

## 3. In

1. **Core** (Rule 6: registry JSON over code, a test in `core/tests/` per clause, regenerated `.schemas`, a `docs/PROGRESS.md` row):
   - the six new classes, levels 1 to 4, with their SRD subclass; the Warlock completed to level 4 with the Fiend Patron; the Paladin's level 3 (ENG-76) and 4; the old four's gaps in the table above;
   - level 4 for every class: the Ability Score Improvement asked and answered through `level_up` (ENG-50), the cleric's refusal fixed (ENG-51);
   - the 72 spells (74 with Invisible) on their class lists, the 29 narrated ones on ENG-55's shell;
   - the rules: Weapon Mastery (the eight properties, the field on every base weapon, the class's choice of weapons, changed on a Long Rest); the Light property's extra attack, which Nick and the Two-Weapon Fighting style ride on; Wild Shape (forms, Temporary Hit Points, the form's statistics over the hero's, no spellcasting, back at 0 or on the Bonus Action), with the four lycanthropes' shape change if it costs nothing more; Unconscious as a condition and Deafened; Bardic Inspiration and the other "after the roll" choices (Cutting Words, Deflect Attacks), if core's reaction offer does not already carry them.
2. **Table** (the cutover is done, CON-55): the new trades in the arrivals book and the clerk's lines for them; a hero template per new trade (CHR-16's shape); the trade's prompt part for the Narrator and the AI player; the Russian names of trades and features; the prologue's party by role (`made_hero.rs`, design 0149 §6.2) for a trade no companion shares; the contract additions the new features need (Rule 1); seat lines for the new options, read by Vera.
3. **Studio**: the trade templates, if they live in `characters/templates/` there; the hero doodles for the new trades (§9 question 1).
4. **App**: the sheet shows the new resources (Focus Points, Sorcery Points, Bardic Inspiration, Wild Shape's uses and form) by the same rules as the existing ones; anything new on the wire is drawn against the canvas.

## 4. Out

- Levels 5 and up, subclasses beyond the SRD's one per class, multiclassing.
- The 22 spells that wait on Wings, Summons, the Godmother, climb and jump, or the long tail; Wild Companion; Second-Story Work. They are still in v1.0: Stas answered on 2026-12-24 07:22Z that all of SRD tier 1 gates v1.0 («Весь первый ярус SRD»), rule-bound items, spells and features included, so each lands with its own box; where tier 1 content appears in the world is planned in the tier 1 content pack thread, which also owns the `docs/roadmap.md` update.
- Hide and Stealth (out since the Demo Run): Cunning Action offers Dash and Disengage, Hide is dropped with a note (§9 question 4).
- Gear: the 19 missing base weapons, the foci, instruments, tools, packs and tool proficiency are Things' (agreed 2026-12-24); this box waits on Things' first core PR for the classes that start with them (§7).
- Placing a new trade in a pack, or new companions. The companions keep their trades; Kit stays a Paladin, Bren a Fighter.

## 5. Exit criterion

Each row names its lowest layer (decision 0080).

1. Each class feature of levels 1 to 4 and each subclass feature of level 3 has a core test per SRD clause, or a `docs/PROGRESS.md` note saying why it is narrated or dropped: core test, no model.
2. Each of the 72 (or 74) spells casts on its class list, with its numbers checked against the SRD page: core test, no model.
3. Each rule of §3 item 1 has its clause tests: core test, no model.
4. Every trade template builds at level 1 with every species and levels to 4 on `recommended` picks alone, the Ability Score Improvement included (the own hero's exit row 1, from 3 to 4 and from 4 trades to 12): table test, no model.
5. The pregens at 2,700 XP level to 4 on the recommended picks (ENG-50, ENG-51): table test, no model.
6. A seeded fight bench of the Mill's two fights, before and after Weapon Mastery reaches Bren, Torva and Kit, reported in the PR: test with no model.
7. Vera reads the new trade answers, the clerk's lines on them and the new seat lines: a person (the fallback, in a cloud thread).
8. One live scene with a made hero of each of three trades the design picks for spread (say a Druid who takes a form, a Rogue, a Monk): a live run smaller than a full run, all AI, subscription only.

Recommended, not an exit row: Stas makes one hero of a new trade on his iPhone and plays Scene 1.

## 6. Scope litmus

Phrases a player would type with a hero of the new trades:

1. "I turn into a wolf and go for its throat": works at this exit (Wild Shape).
2. "I stab him while he's busy with Bren": works (Sneak Attack).
3. "I sing to steady Kit before he swings": works (Bardic Inspiration).
4. "I knock the goblin flat with my staff": works (Topple, for a trade with Weapon Mastery).
5. "I put the guards to sleep": works (Sleep, with Unconscious).

5 of 5 get better, so the box clears the litmus.

## 7. With Things

Agreed between the two threads on 2026-12-24:

- Each core PR is its own branch off `master` and merges by merge commit; no PR stacks across the boxes.
- New trades writes `classes/`, `subclasses/`, `spells/`, the class-feature and spell effects, `feats/`, and the `mastery` field on the base weapons; Things writes `items/` (the field aside), `effects/item/` and `actions/items/`. Things' magic weapons name their base item, so they get its mastery with no second edit. When an item casts a spell, Things waits for this box's spell.
- Things lands the missing base weapons, armour, foci, instruments, tools, packs and tool proficiency in its first core PR; the Bard, Druid, Monk and Rogue PRs here wait on it.
- `docs/PROGRESS.md`: each box adds rows in its own sections; on a conflict, union by name and re-pad.
- One table pin PR open at a time across both boxes. The thread that opens one tells the other; the other merges main in after it lands. One pin may carry both boxes' core commits.
- Decision numbers: 0153 here, 0154 for Things.

## 8. Cost

- Stas: 2 reads with `/lgtm` (this page and the design, one PR), the answers to §9, 0 table hours required (one optional hero), 0 code reviews unless he asks.
- Subscription: about 20 core PRs (one per class, Weapon Mastery, the Light extra attack, Wild Shape, the two conditions, the level 4 fix, about 5 spell batches), 6 to 9 table PRs (contract, templates and arrivals book, prompts and words, party by role, pins), 1 or 2 studio PRs, 1 or 2 app PRs; the bench and one small live run. Lev's design prices it per PR.
- Art: the doodles of §9 question 1, if yes.
- Calendar: not priced.

## 9. Questions for Stas

1. **Which trades does the arrivals book offer?** All eight new ones (Bard, Druid, Monk, Paladin, Ranger, Rogue, Sorcerer, Warlock) beside the four, so twelve. Then the clerk offers four answers and "Something else" unfolds the rest, as "Someone rarer" does for species, and each new trade owes 26 doodles (13 peoples, he and she): 208 figures, twice the 104 drawn so far (decision 0150). Recommendation: all eight, and the doodles drawn in one batch on the recipe of 12-19 before the arrivals-book PR.
2. **Take the Invisible condition into this box?** It lands Invisibility and See Invisibility here, and Things' Dust of Disappearance with it; core has the "can't see" half already (Blinded, vision). Recommendation: yes, one more rule PR.
3. **Metamagic for the Sorcerer at level 2?** It sits in the long tail today, but without it the Sorcerer's level 2 is Font of Magic alone. Recommendation: yes, the SRD's options that need no rule outside this box (Careful, Distant, Empowered, Extended, Quickened, Seeking, Twinned), the rest dropped with a note.
4. **Hide stays out?** The Rogue's Cunning Action would offer Dash and Disengage, Hide dropped with a note. Recommendation: yes, until a box brings Hide and Stealth back.
5. **Weapon Mastery reaches the company at once?** It is a level 1 feature of Bren's, Torva's and Kit's trades, so the Mill's fights get harder for the foes the day it lands. Recommendation: yes, with the bench of §5 row 6 in the same PR as the pin.

## 10. Questions for the system design (Lev)

1. The PR split in the fork, in what order, and which pin moves carry them, given §7 and the upstream sync in flight (`core/sync-upstream`, upstream 0bc042a: `level_up` returns an error instead of panicking, `OwnedBy(PlayerId)` replaces `PlayerControlledTag`, one Lua engine per thread).
2. The "after the roll" choices (Bardic Inspiration, Cutting Words, Deflect Attacks, Slow Fall): does core's reaction offer and the seat's reaction `cost` (contract dev.90) carry them, or is there a new command or event (Rule 1)?
3. Wild Shape on the wire and in views (Rule 3): what the seat, the AI player and the Narrator see of the hero in a form, and which numbers of the beast's block stay in the DM view.
4. Weapon Mastery's effects on the wire: which outcomes (pushed, toppled, slowed, sapped, vexed, grazed, cleaved) need an event, and which are already a condition or a move.
5. Level 4's Ability Score Improvement through `level_up`: the prompt and its answer for the human, the AI player and the clerk's `recommended` picks.
6. The arrivals book with twelve trades: the answer lines, the clerk's line per trade, and the prologue's party by role for a trade no companion shares; Zoya's read of the party table, Vera's of the lines.
7. Which spells and features the Narrator tells (narrated) and how the prompt learns of them, so a narrated spell's effect stays honest (Rule 4: no roll, no outcome the engine did not rule).
