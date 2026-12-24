# New trades («Новые ремёсла»): system design

Status: Proposed. Lev Neiman, 2026-12-24, branch `table/new-trades-scope-and-design` at main 9192f4c; fork `StGerman/nat20` `master` at 94782d6; contract 1.0.0-dev.90. Scope: `docs/scope/new-trades-scope.md` (Proposed, same branch, not yet accepted: §15 question 1). The page is written for the recommended answers to the scope's §9; §15 says in one line each what the other answer changes. It answers the seven questions of the scope's §10 by number (§4). The choices with real alternatives are in decision 0153 (Proposed). Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read of §10 were made on 2026-12-24; §16 quotes them and says what they changed.

## 1. Summary

A player picks one of twelve trades in the arrivals book instead of four, and the trade is felt in three places that do not exist today: a fighter's weapon does something besides damage, a druid fights as a wolf with the wolf's teeth and her own wounds, and a bard's song comes back later as a die on a friend's failed roll, with the bard named in that roll.

The moment a player would retell: "Kit was haggling with the reeve over our pay, I'd sung to him before he started, he rolled a nine, and my die made it thirteen." The question the song puts to the bard is whose next roll matters most. It is not free: the bard has as many dice a day as her Charisma modifier, a friend holds one at a time, and out of a fight it goes on that friend's first failure, whatever it was.

Nothing here is remembered in a prompt. A form, a held die, a spell that lasts and what a ranger has learned of her quarry are each an engine record that state shows at any later round. The 29 spells the Narrator tells are given their own words on the event and a named effect while they last, because a model asked for what it was not given invents it.

## 2. Where this page differs from the scope

Said once, here; §15 asks Stas.

1. **The Ability Score Improvement is asked by core already.** Core has the prompt (`LevelUpPrompt::AbilityScoreImprovement`, 2 points, no score above 20); the table's adapter refuses to pass it on (`adapter/choices.rs`: "which level_up cannot ask yet"). So half of ENG-50 is table work, and it needs no new wire type (§4 answer 5).
2. **Wild Shape does not end "at 0".** SRD 5.2.1: the druid keeps her own Hit Points, gains Temporary Hit Points equal to her Druid level, and the form ends when she is Incapacitated or dies. A druid at 0 is Unconscious, so Incapacitated, so herself again. The form's own Hit Points (the 2014 rule) are never used. So Unconscious lands before Wild Shape (rules W7, U1).
3. **A narrated spell has no record today.** The table shows the cast as its `action` event and a save's roll; the Narrator tells it "from the spell's name and the roll" (ENG-55's Status). Thirty-one more spells on that shell are thirty-one invitations to invent, and a disguise that lasts an hour lives only in the model's memory. This page adds the spell's own words to the event and a named effect while it lasts (rules N1 to N3). Two of the 31, Light and Darkvision, are data now: core has light and Darkvision since ENG-54.
4. **Divine Sense and Hunter's Lore cannot be narrated.** The 12-11 list tags them "narrated (data)". What they reveal is stat-block data (a creature's type, its immunities), and narration is public text, so telling them breaks Rule 3. Here the engine resolves both and puts the answer on the knower's own sheet (§7).
5. **"After the roll" has no carrier out of a fight.** Core's reaction offer carries all four in a fight. Out of a fight the engine asks nobody (protocol §4.3: Tactical Mind is declined there today), and most checks at this table are rolled out of a fight. Without rule A4 the scope's litmus line 3 works only in a fight.
6. **The Warlock's table is wrong at level 4 already**, not past 5: core gives 2 cantrips at level 4, the SRD 3; prepared spells go wrong from level 5 (5 for 6, then 2).
7. **Core's Tactical Mind spends a Reaction.** The SRD names none. Fixed with rule A2, in the same PR.
8. **26 core PRs, not about 20, and 11 table PRs, not 6 to 9**: two seeds with their tests, three kits, the narrated record and a content-lock move of its own after each contract PR are not in the scope's count (§12). The price is Yan's.
9. **Twelve trades at one exit is the wrong shape for the art and for Things' wait.** Four of the eight wait on Things' first core PR, and all eight on their drawn figures (104 since Stas's card of 2026-12-24, rule H0). Here a trade is offered the day its own parts are at the content lock (rule H1), so the first four open without the rest.
10. **The live row's three trades.** Sneak Attack and a Monk's blows are all engine, and a test with no model sees them whole. A live scene is for what only a model can get wrong: a Druid (is the form told, and does she stop casting), a Bard (does the song come back in the telling), a Ranger at level 3 (does what only she knows stay out of the public text).

## 3. Records

| Fact | Who writes it, when | Who reads it | Where the player sees it |
|---|---|---|---|
| A weapon's mastery property (`mastery` on the 38 base weapons). **New** | The weapon's file; a weapon that names a base weapon takes its property | The engine, on a hit or a miss by a hero who masters that kind | The attack option's short text; then the roll, the condition or the move |
| The kinds a hero masters. **New** | The engine, at the build and at the end of each Long Rest, from the weapons equipped, then carried (rule M2) | The engine; the sheet | The sheet's weapon line names the property |
| A mastery's short effect on a creature (sapped, slowed, vexed). Exists as `effect_started` / `effect_ended` | The engine, on the hit | The engine; the Narrator; **new:** the seat of whoever laid it (§7) | A seat line after the hit, and the foe's next roll |
| The form a creature is in (`form` in state, `form_changed`). **New** | The engine, when the form is taken and when it ends, with why | Every state view, the seat, the Narrator, the AI players, the app's sheet | The seat line, the sheet (the form's numbers are the hero's own now), the narration |
| The forms a druid knows | The level-up choice at levels 2 and 4; the template's `recommended` | The engine (which forms the option offers), the sheet | The Wild Shape option's variants |
| A held Bardic Inspiration die: an effect on the holder whose source is the bard. Exists as an effect | The engine, on the bard's Bonus Action; ended by the roll it joins or after an hour | The engine; the holder's sheet; the bard's seat (§7) | Holder: the sheet and the offer. Bard: "rolls your die", with the roll |
| What a feature has revealed to one hero about another creature (`Sheet.revealed`). **New** | The engine, while Hunter's Mark is on the quarry (level 3 Hunter) or Divine Sense lasts | That hero's player only, and the DM view | The hero's own sheet and one seat line. Others learn it only if the hero says it |
| A narrated spell's own words (`narrated` on its `action`). **New** | The adapter, from the spell's short text in core | The Narrator (what to tell), Dina (what was told beyond it), the seat when the Narrator fails | The narration; else the same words as a seat line |
| A narrated spell that lasts: an effect named for the spell, with no rule. **New** in core | The engine, at the cast; ended by its duration or Concentration | State (`effects`), the Narrator at any later scene, the sheet | The sheet lists it until it ends |
| A condition that did not take because the target is immune (`condition_immune`). **New**, handed here by the bestiary design's §11 | The engine, when I1 blocks a condition a creature tried to lay | The Narrator only (DM view) | The telling says it did not take; no word of why |
| A trade's template (`characters/templates/<trade>.json`, picks to level 4). Exists for four | Its author in nat20-studio | The build, the clerk's fit, the level-up's `recommended`, rule H1 | The hero the book describes; the marked pick at a level-up |
| Who leaves the company for a hero of each trade (§4 answer 6) | `made_hero.rs`, from the table Stas accepts | `cast`, the prologue's scenes | Three companions on the road, one with the show's dragon |
| The SRD seeds: class tables and feature names, levels 1 to 4; the 141 spells of levels 0 to 2. **New** | One PR each, once, by a script from the SRD pages; never a class or spell PR | The numbers tests, the account tests, Yan's sweep | Never. It is why a Warlock has three cantrips at level 4 |
| A class's account of its SRD features (`core/tests/data/classes/<id>.test.json`). **New** | The class's author | The account test, the reviewer, the box that restores a dropped feature | A trade never does less at the table than its note says |

Cut: a record of which mastery kinds a hero chose (they follow the weapons); a Narrator note of who is disguised (the effect is the record); the form's block as a monster record in any player view (Rule 3); a counter of dice the bard has given (the pool on her sheet is the count).

## 4. The scope's questions, by number

1. **PR split and pins.** §12. Four lanes: rules and kits (serial, the only PRs that touch `core/src/` and `.schemas/`), classes, spells, the table. Every core PR branches from `master` after `core/sync-upstream` merges; the sync's own table pin comes first and is not this box's, because the adapter must follow `OwnedBy(PlayerId)` and one Lua engine per thread before anything else is pinned. ENG-51 is diagnosed on the synced `master`, where `level_up` says why it refuses instead of panicking. This box moves the pin three times (after the rules, for the first four trades, for the last four) and the content lock twice, each lock move after the contract PR that shows what its trades do, so no trade opens before the wire can show it; one pin PR open at a time across both boxes (scope §7); a pin lists every core PR between its two revs, Things' included.
2. **After the roll: no new command or event.** In a fight core's reaction offer carries all four, as it carries Tactical Mind today (trigger `d20_check_performed`, a body that adds a die to the roll before it is logged), and the seat's reaction `cost` says what it spends. Two additions: `cost` learns to name a pool (a Focus Point, a use of Bardic Inspiration), and the bard's seat hears when her die is rolled (§7). Out of a fight nobody is asked (rule A4). Deflect Attacks is two offers: reduce, then, if the blow came to nothing, one redirect option per creature in reach. Slow Fall lands with a core test and has no reader at a table until a scene can drop someone.
3. **Wild Shape in views.** One optional `form` (the beast's id and name) on every view of the creature, and one public event when it changes. Other players and their AI see the name, the health band and nothing else of the form. The owner sees the form's Armor Class, Speed, Strength, Dexterity, Constitution and attacks, because they are her sheet's own lines now, beside her own Hit Points, Temporary Hit Points and mind. Nobody but the DM view ever sees the block as a monster record: its Challenge Rating, XP, hit dice and block Hit Points are not on any sheet (and the 2024 rule never uses them). The Narrator reads `form` from state, not from memory.
4. **Weapon Mastery on the wire: no new event.** Topple is a saving throw and `condition_added` (Prone, with `by`). Push is a `moved`, as Thunderwave's and the Satyr's are. Graze is a `damage_taken`. Cleave and Nick are an attack roll each. Sap, Slow and Vex are short effects, which already have `effect_started` and `effect_ended`; those reach only the target's owner today, so the fighter who sapped a goblin never hears of it. §7 sends them to the seat of whoever laid the effect as well.
5. **Level 4.** No new wire type. The adapter asks core's improvement as two level-up choices of one pick each, "first" and "second", over the six abilities; the same ability may be taken twice, and one at 20 is not listed. Before them comes the Feat choice (rule Lv1) with the improvement recommended. The human sees the two choices on the level-up page with the recommended pick marked. An AI player answers with no picks and takes `recommended`, unless its card gives it a reason. The clerk is not asked: levels above 1 are the template's `recommended` (creation design §4.9), which gains its level 4 lines: the trade's own ability twice, or once each with Constitution when it stands at 19.
6. **Twelve trades.** The trade question works as the species question does: four answers and one that unfolds the rest (§10). With the model's clerk (decision 0147, Proposed) the four are his, fitted to this hero, each naming a different trade; the written pool keeps today's four first. The party by role, for Zoya's read and Stas's word:

   | The hero's trade | Leaves, owns the show | Met at Saltmouth | Met at the Halfway |
   |---|---|---|---|
   | Fighter, **Ranger** | Bren | Kit | Torva, Ilsa |
   | Barbarian, **Monk**, **Rogue** | Torva | Kit | Bren, Ilsa |
   | Cleric, **Paladin**, **Druid** | Kit | Bren | Torva, Ilsa |
   | Wizard, **Sorcerer**, **Warlock**, **Bard** | Ilsa | Kit | Bren, Torva |

   The rule behind it (H2): the hero takes the seat of the companion whose work in a fight is nearest theirs, and after the swap the four always hold someone who can give Hit Points back to another and two who can stand in front. Kit leaves for three trades of twelve, Ilsa for four, Torva for three, Bren for two. Cost to the player: a Cleric, Paladin or Druid never travels with Kit, the companion with the most written about him (Zoya, §16).
7. **What the Narrator tells.** Twenty-nine spells (§2 item 3) and two features that are a line on the sheet (Druidic, Thieves' Cant). The prompt learns of a narrated spell from the record, never from a list in the prompt: the `action` event carries the spell's own short text, and state carries its effect while it lasts. The `dm` prompt gains one paragraph, proposed: "When an action carries `narrated`, tell what those words say happens and nothing more. It changes no one's health, place or condition and settles no roll. Where it would decide something a creature resists, call the check and let the engine roll." Dina gains one rule: a narrated spell told with a number, a condition or a settled roll is a flag.

## 5. Rules

Each is a statement a test with no model can check. Numbers are SRD 5.2.1's, read from its class, weapon and condition pages.

**Classes and spells (core tests).**

| Id | Rule |
|---|---|
| K1 | The class seed holds, for each of the 12 classes and its SRD subclass at levels 1 to 4: hit die, saves, armour and weapon training, skills offered and how many, every column of the class table, and every feature's name. A class PR never edits it. `class_tables_match_the_srd` compares each class in core with its row. Known first failure: the Warlock (§2 item 6). |
| K2 | Every feature name in a class's seed row is in its account file under `entries` (with the id that carries it), `told` (a sheet line the Narrator reads), or `dropped` (with the box that brings it, or `none`). `told` is allowed only for a feature that changes no roll, no number and no legal action. |
| K3 | Every `entries` feature has a test per SRD clause in `core/tests/class_<id>.rs`. |
| K4 | A class PR's diff has nothing under `core/src/` or `.schemas/`. What needs Rust goes to a kit PR first. |
| K5 | A subclass's always-prepared list holds every listed spell core has; a missing one is in `dropped` with its box. Circle of the Land offers Arid and Temperate whole; Polar and Tropical each lack one spell until Wings. |
| S1 | The spell seed holds the 141: level, school, classes, casting time, range, duration, Concentration, Ritual, the save's ability, the dice at base level. Every core spell of levels 0 to 2 matches its row, the 45 already there included. |
| S2 | Every landed spell is on the list of every landed class its row names. |
| S3 | A seed row is landed, or `held` with its box (the 22). `held` changes only in a PR of its own. |
| N1 | A narrated spell changes no Hit Points, condition, position or roll, and spends only its cost. Its save, where it has one, is rolled by the engine and logged. |
| N2 | A narrated spell that lasts longer than its casting leaves an effect named for the spell on its target (on the caster, when it targets a place or a thing) until its duration or Concentration ends. The effect has no rule. |
| N3 | A spell with the Ritual tag that its caster has ready (for a Wizard, has in the book) is offered out of a fight in a second form that spends no slot. If core cannot say this with a flag and a variant, Ritual Adept is `dropped: long-tail` and the rule waits. |

**Weapon Mastery and the Light property (core tests).**

| Id | Rule |
|---|---|
| Li1 | After an attack with a Light weapon in the Attack action, the engine offers one extra attack with a different Light weapon the hero holds, as a Bonus Action, once a turn. Its damage adds no ability modifier unless that is negative. The Two-Weapon Fighting feat adds it. |
| M1 | Each of the SRD's 38 base weapons names its property (Vex 8, Slow 7, Sap 6, Topple 5, Nick 4, Push 4, Graze 2, Cleave 2), checked against a table in the test. |
| M2 | A hero uses a property only when the class grants Weapon Mastery and the weapon's kind is one the hero masters: three kinds for a Fighter, two for a Barbarian (melee only), Paladin, Ranger and Rogue. The kinds are set at the build and at the end of each Long Rest to the weapons equipped, then carried, in that order. No one is asked. |
| M3 | A property that is always to the hero's good is applied without asking: Graze, Sap, Slow, Topple, Vex, Nick, Cleave. Push alone is chosen, before the swing: the attack option of a Push weapon has two forms, with and without. |
| M4 | Cleave: once a turn, after a melee hit, one more attack roll with the weapon against the hostile nearest the hero that is within 5 feet of the first target and in reach; its damage adds no modifier unless negative. Never an ally. |
| M5 | Graze: a miss deals damage equal to the ability modifier used, of the weapon's type, when that is above 0. |
| M6 | Nick: the Light extra attack is part of the Attack action, once a turn, and leaves the Bonus Action. |
| M7 | Push: on a hit a Large or smaller target moves up to 10 feet straight away, as far as free space allows. |
| M8 | Sap: on a hit the target has Disadvantage on its next attack roll before the start of the hero's next turn. |
| M9 | Slow: on a hit that deals damage the target's Speed is 10 feet lower until the start of the hero's next turn, never more than 10 from this property. |
| M10 | Topple: on a hit the target makes a Constitution save against 8 plus the ability modifier used plus the Proficiency Bonus, or is Prone. |
| M11 | Vex: on a hit that deals damage the hero has Advantage on the next attack roll against that creature before the end of the hero's next turn. |
| M12 | A monster never uses a mastery property. |

**Wild Shape (core tests).**

| Id | Rule |
|---|---|
| W1 | Wild Shape is a Bonus Action that spends one use: two uses, one back on a Short Rest, all on a Long Rest. It offers the forms the druid knows. |
| W2 | Known forms are Beast blocks in core with no Fly Speed: four of CR 1/4 or less at level 2, six of CR 1/2 or less at level 4, asked at the level-up. Recommended at 2: Rat, Riding Horse, Spider, Wolf. Changing one on a Long Rest is dropped with a note. |
| W3 | Taking a form gives Temporary Hit Points equal to the Druid level. |
| W4 | In a form the Armor Class, Speed, size, senses, Strength, Dexterity, Constitution, attacks and traits are the form's. Hit Points, Hit Point Dice, Intelligence, Wisdom, Charisma, class features, feats and proficiencies stay the druid's. A skill or save uses the higher of the two bonuses. |
| W5 | In a form no spell is offered, each with its reason. Concentration on a spell already cast holds. |
| W6 | Worn and carried things merge: they do nothing in a form and come back with the druid. The SRD's other two choices (drop, wear) are not built. |
| W7 | The form ends on the druid's Bonus Action, on taking another form, after hours equal to half the Druid level, when she dies, and when she is Incapacitated. It has no clause for 0 Hit Points: rule U1 ends it. |
| W8 | The form's block Hit Points, hit dice, CR and XP are never read. |

**Conditions and choices after the roll (core tests).**

| Id | Rule |
|---|---|
| U1 | Unconscious is an effect: with it come Incapacitated and Prone; Speed 0; attack rolls against the creature have Advantage; Strength and Dexterity saves fail; a hit from within 5 feet is a Critical Hit; Prone stays when it ends. A creature at 0 Hit Points has it. |
| U2 | Sleep: a failed Wisdom save is Incapacitated to the end of the target's next turn, a second failure Unconscious for the spell. It ends on damage or on the action of a creature within 5 feet. An Elf, and a block immune to Exhaustion, pass without a roll (the first reader of that word, bestiary rule I2). |
| D1 | Deafened exists as an effect and as a word immunity reads. Its one clause, failing a check "that requires hearing", has no reader and is a note. |
| V1 | Invisible: attack rolls against the creature have Disadvantage and its own have Advantage; Advantage on Initiative; it is no target for what needs sight. None of it holds against a creature that can see it (See Invisibility). The spell ends as its text says. |
| A1 | A feature that answers a roll is offered to its user through core's reaction offer once the d20 is known and before the result is logged. The logged roll shows the final total and the die added or taken, as its own entry. |
| A2 | It costs what the SRD says: a held Bardic Inspiration die and Tactical Mind spend no Reaction; Cutting Words, Deflect Attacks and Slow Fall do. |
| A3 | A creature holds one Bardic Inspiration die at a time, for an hour. The bard has as many a Long Rest as her Charisma modifier, at least one. |
| A4 | Out of a fight nobody is asked. A held die is rolled by the engine on the holder's first failed D20 Test and logged with it. Cutting Words and Tactical Mind stay declined out of a fight, as today. |
| A5 | An offer's trigger says who rolled and whether it failed or hit. Never a total, a DC or an Armor Class. |
| A6 | Deflect Attacks takes 1d10 plus the Dexterity modifier plus the Monk level off the hit. When nothing is left, one redirect is offered per creature in reach for 1 Focus Point: a Dexterity save, or two Martial Arts dice plus the Dexterity modifier, of the attack's type. |
| Lv1 | At level 4 every class gets the Feat choice: Ability Score Improvement, recommended; each Origin feat core has that the hero lacks; for a class with the Fighting Style feature, each style it lacks. Never a Divine Order. Grappler waits until a hero can grapple. |
| Lv2 | Every class in core reaches level 4 on its recommended picks, the cleric included (ENG-51). |

**The table (table tests).**

- T1. Every `effect.condition.<word>` in the pinned core is a contract `Condition` (bestiary rule T2, now with three more words), and a creature at 0 Hit Points shows Unconscious once.
- T2. Whenever a creature is in a form, every view of it carries `form`. No view but its owner's sheet and the DM's carries a number of the form.
- T3. `revealed` appears on the knower's own sheet and nowhere else. The visibility scan fails on a creature type, an immunity, a resistance or a vulnerability in any other player view, `text` or `message`.
- T4. A scripted monster never submits what its condition refuses. Frightened, it does not move closer to the source. Charmed, it does not target the charmer. Turned, it spends its move going away from the cleric and does nothing else. Unconscious or Incapacitated, it ends its turn.
- T5. The improvement is asked as two choices (§4 answer 5), and an unanswered one takes `recommended`.
- T6. Each pregen at 2,700 XP reaches level 4 on its recommended picks (ENG-50).
- T7. Every template present builds at level 1 with every species and every set of arms, and levels to 4 on `recommended` alone.
- H0. Figures go by look, not by trade (Stas, card, 2026-12-24 16:43Z: «12 классов, рисунки по облику»). All twelve trades stay a choice in the book; a figure is drawn per look, and the table maps each trade to its look: Fighter and Paladin share the Fighter's figures, Wizard, Sorcerer and Warlock the Wizard's, Ranger and Rogue one new look in leathers; Bard, Druid and Monk get a look each. Four new looks, 26 figures each (13 peoples, he and she): 104 new figures, not 208. The file name keeps decision 0150's `<people>-<he|she>-<look>.webp`, where the look is a trade's id or `leather`; the test that every figure the book can name exists reads the map. Paladin, Sorcerer and Warlock need no new drawing.
- H1. A trade is offered when, at the content lock, it has its template and the figures of its look (H0), and, in this repo, its lines in `arrivals/lines.json`, its part in the `player` prompt, its Russian name and its row in the party table. One test names what a present template lacks. A trade with no template is not offered and nothing fails.
- H2. The party table of §4 answer 6; after the swap, the four hold at least one who can restore another's Hit Points and at least two with a d10 or d12 Hit Die.
- H3. Each trade's part of the `player` prompt and its line for the Narrator name one thing the trade does outside a fight (§6, last column).

## 6. What each class lands

Levels 1 to 4 with the SRD subclass. "Rule here" is a rule of §5; everything else is data in the class PR.

| Class | Rule here | Told (a sheet line) | Dropped, and its taker | Outside a fight (H3) |
|---|---|---|---|---|
| Bard, College of Lore | Bardic Inspiration, Cutting Words (A1 to A5) | | | the song before a friend's attempt |
| Druid, Circle of the Land | Wild Shape (W) | Druidic | Wild Companion: Summons. One spell each of Polar and Tropical: Wings | a small shape where a person can't go |
| Monk, Warrior of the Open Hand | Deflect Attacks, Slow Fall (A6) | | The Grapple and Shove of an Unarmed Strike: `none` yet. The doubled jump: climb and jump | speed, and empty hands where arms are taken at the door |
| Paladin, Oath of Devotion (ENG-76) | Weapon Mastery; Divine Sense (`revealed`) | | Command beyond Drop and Halt: the Godmother | the words sworn; knowing what stands behind a door |
| Ranger, Hunter | Weapon Mastery; Hunter's Lore (`revealed`) | Deft Explorer's two languages | | learning what a creature cannot be hurt by before the fight |
| Rogue, Thief | Weapon Mastery | Thieves' Cant | Hide: scope §9 question 4. Second-Story Work: climb and jump | Expertise; quick hands at a lock or a pocket |
| Sorcerer, Draconic Sorcery | Metamagic (its own PR) | | Command's obeying: the Godmother | a spell cast with no word or gesture (Subtle, narrated) |
| Warlock, Fiend Patron | | | Of the 14 invocations open by level 4: Pact of the Chain: Summons; Otherworldly Leap: climb and jump. Suggestion and Command's obeying: the Godmother | a Short Rest gives the slots back; a face that is not one's own |
| Barbarian, Fighter | Weapon Mastery | | | as today |
| Cleric | Turn Undead (data, with T4) | | | as today; Thaumaturge |
| Wizard | Ritual Adept (N3) | | | a ritual that costs no slot |

Metamagic: all ten SRD options. Nine are data; Subtle is narrated. The scope's list of seven leaves out Heightened and Transmuted, which need no rule outside this box.

## 7. Contract

Goals: (1) at any later round state says what form a creature is in, what lasting spell is on it and what a hero has learned, so nobody remembers an event; (2) a player sees what their own act did to another creature; (3) nothing of a stat block reaches a player view except through the knower's own sheet; (4) additive within v1 (Rule 2).

| Change | Type | View (Rule 3) |
|---|---|---|
| `ActionCost.pool: Option<PoolCost>`, `PoolCost { id, amount }`: the pool an option spends from | new optional field and struct | as the option: its actor and the DM |
| `form: Option<Form>` on `CreatureFull`, `CreatureObserved` and `Sheet`; `Form { id, name }` | new optional field and struct | wherever the creature is shown |
| `form_changed { actor, form, reason }`, `form` absent when the creature is itself again; `reason` is taken, left, expired or dropped | new event | public |
| `narrated: Option<String>` on `action`: the short text of an effect the engine does not resolve | new optional field | as the event: public. It is the text the caster's option already showed |
| `Sheet.revealed: Vec<Revealed>`, `Revealed { about, by, creature_type, immunities, resistances, vulnerabilities }`, left out when empty | new optional field and struct | the sheet's owner and the DM. No observed view gains a field |
| `condition_immune { target, condition, source }` | new event | DM only |
| `effect_started` and `effect_ended` also reach the owner of `source`; `effect_ended` gains `roll`, the roll that used the effect up, when one did | wider visibility; new optional field | DM, the target's owner, the source's owner |

No change for: Unconscious, Deafened and Invisible (already in `Condition`); the improvement (two `LevelUpChoice`s, a sentence in protocol §4.14 and a fixture); Topple, Push, Graze, Cleave, Nick; the reaction offers. `contract/protocol.md` gets the visibility rows and rule A4's sentence. Fixtures: a Monk's turn (a pool cost, Deflect and a redirect); a Druid takes a Wolf, casts nothing, drops at 0; a narrated cast that lasts; a Hunter's mark with `revealed` on her sheet and on no other view; a Fighter saps a goblin and hears of it. The policy PR changes no request or response and says so (Rule 1).

## 8. Carrier for each owed row

No board was given, and this box places no trade in a pack. Four things here touch the board and are not mine to answer; they are §15 question 10: the words a made Paladin swears at level 3; who a Warlock's patron is in Wend before level 3; whether Divine Sense finds the Lodger; and the party table of §4.

## 9. Failure

| Roll or call | Failing it brings |
|---|---|
| The d20 Test a held die joins | The die is rolled and spent; if the total still fails, the failure stands as the Narrator staked it |
| Cutting Words that does not turn the success | The use and the Reaction are spent; the hit or the check stands |
| Topple's save passed; Push with no free space | The hit's damage and nothing more |
| Deflect Attacks that leaves damage | Less damage, no redirect, the Reaction spent |
| A druid in a form brought to 0 | She is herself, Unconscious and making death saves, as anyone |
| Sleep, first save passed | The slot is spent and the guard is awake and knows it |
| Turn Undead's save passed | The undead acts as it would |
| A level-up choice nobody answers | `recommended` |
| An AI player does not answer an offer | Declined, as today |
| The Narrator does not answer a narrated cast | The seat prints the spell's own words from the event |
| The clerk's turn fails at the trade | The written four and "None of these." |
| A trade lacks a figure or a line at the lock | It is not offered (H1) |

## 10. Player-facing lines (for Vera, alone)

First drafts, mine, in the clerk's voice rules (creation design §4.2). The clerk says «ты». English first, Russian after the slash; where a Russian form differs by gender, both are written. «Воин», «Бард» and «Друид» stand for heroes.

The clerk asks "What's your trade?" / «Чем зарабатываешь?» The screen shows four answers and a fifth:

> None of these. / Ничем из этого.

It unfolds the rest. Each answer, then the clerk's line on it:

> I sing, and people do better than they can. / Я пою, и у людей выходит лучше, чем они умеют.
>
> "Just as you say. When it goes well, they'll say they did it themselves. When it goes badly, they'll remember who was singing." / «Так и запишем. Выйдет хорошо — скажут, что справились сами. Выйдет плохо — вспомнят, кто пел».

> I know the woods, and I can walk in a beast's shape. / Я знаю лес и умею ходить в зверином обличье.
>
> "Just as you say. Then I write the description twice. For the second, come in on four legs and hold still." / «Так и запишем. Тогда приметы пишу дважды. За вторыми приходи на четырёх лапах и не вертись».

> My hands are all I carry, and they're enough. / У меня с собой только руки, и мне хватает.
>
> "Just as you say. Under 'carries' I put: nothing. They'll search you longer than anyone; nobody at the gate believes that line." / «Так и запишем. В графе „при себе“ пишу: ничего. Обыскивать тебя будут дольше всех: этой строке у ворот не верят».

> I gave my word once, and I fight to keep it. / Я однажды дал / дала слово и дерусь, чтобы его сдержать.
>
> "Just as you say. I'll copy the word out in full. People here like to read what they can hold you to." / «Так и запишем. Слово перепишу целиком. Тут любят читать, на чём тебя можно поймать».

> I find those who don't want to be found. / Я нахожу тех, кто не хочет, чтобы их нашли.
>
> "Just as you say. Hardly anyone in this port wants to be found. You'll have work, and nobody to drink with after it." / «Так и запишем. В порту мало кто хочет, чтобы его нашли. Работа у тебя будет, а выпить после неё будет не с кем».

> I get into places I wasn't asked into, and out again. / Я вхожу туда, куда не звали, и выхожу обратно.
>
> "Just as you say: and out again. So you'll be the one they send in first. Every time." / «Так и запишем: и выхожу обратно. Значит, первым посылать будут тебя. Каждый раз».

> Things happen around me, and I've learned to aim them. / Вокруг меня всё случается само, а я научился / научилась это направлять.
>
> "Just as you say. Whatever happens in this town from today, they'll ask first where you were." / «Так и запишем. Что бы теперь ни случилось в городе, сперва спросят, где был ты / где была ты».

> What I can do was lent to me, and I'm paying it back. / То, что я умею, мне дали в долг, и я плачу.
>
> "Just as you say. Your name is in another book already, then. I don't ask whose hand it's in; mine is the neater." / «Так и запишем. Значит, твоё имя уже есть в другой книге. Чей там почерк, не спрашиваю: мой ровнее».

At the table. Your friend the bard sings to you before you try a lock. The table prints:

> Песня Барда с тобой. Она поможет один раз, когда у тебя не выйдет. / The Bard's song is with you. It will help once, when something goes wrong.

You fail, and the song helps. You see, and then the bard sees:

> Не вышло, но песня Барда тянет тебя дальше: вышло. / You failed, but the Bard's song carries you: you made it.
>
> Твоя песня выручила Воина: замок поддался. / Your song saw the Fighter through: the lock gave way.

In a fight your blow misses while you hold the song. Your choices:

> Бросить кость Барда / Roll the Bard's die
>
> Приберечь её / Keep it for later

Your druid takes a wolf's shape, tries to cast, and later falls. The table prints, in turn:

> Друид оборачивается волком. / The Druid takes the shape of a wolf.
>
> В зверином облике ты не можешь колдовать. / You can't cast spells in a beast's shape.
>
> Волчий облик спадает. Друид без сознания. / The wolf's shape falls away. The Druid is unconscious.

And two lines in her list of choices:

> Звериный облик: волк / Beast shape: wolf
>
> Вернуть свой облик / Return to your own shape

Your fighter's weapon does more than wound. After a hit the table prints one of:

> Твой удар сбил гоблина с толку: в следующий раз ему труднее попасть. / Your blow has rattled the goblin: its next attack is harder to land.
>
> Гоблин захромал: до твоего следующего хода он движется медленнее. / The goblin is limping: until your next turn it moves slower.
>
> Слабое место найдено: твой следующий удар по гоблину будет точнее. / You have found its weak spot: your next attack on the goblin is surer.

With a heavy club, your list has two lines for one attack:

> Удар палицей: отбросить / Club: knock him back
>
> Удар палицей: оставить на месте / Club: keep him where he is

Your ranger has marked a goblin. Only you see:

> Твоя метка говорит: яд гоблина не берёт, а огня он боится. / Your mark tells you: poison does nothing to the goblin, and it fears fire.

Your hero reaches level 4. The page asks, twice:

> Выбери, что у тебя стало лучше. / Choose what you have got better at.
>
> И ещё раз. Можно то же самое. / And once more. The same again is allowed.

with the answers «Сила», «Ловкость», «Телосложение», «Интеллект», «Мудрость», «Харизма» / Strength, Dexterity, Constitution, Intelligence, Wisdom, Charisma.

(For the thread, not for Vera: each trade also owes one written objection and the clerk's answer to it, in the PR that adds the lines, read by Vera then. The Warlock's line adds "another book" to the world; Zoya reads it before Vera. "Без сознания" is today's line. The Russian trade names owed to `class_ru`: бард, друид, монах, следопыт, плут, чародей, колдун.)

## 11. Out

- A prompt out of a fight for a choice that spends the chooser's own use (Cutting Words, Tactical Mind): decision 0153, option 1C; it goes to Stake before the roll (backlog), which redesigns the check out of a fight anyway.
- Choosing mastery kinds freely, and choosing Cleave's target: decision 0153, option 2B, when a trace shows a hero who wanted another.
- The 22 held spells, Wild Companion, Second-Story Work, Hide, levels 5 and up: the scope's §4.
- A hero's Grapple and Shove, and the Grappler feat: no box yet; filed by Yan.
- The four lycanthropes: one block PR after Wild Shape, on the bestiary's rules, using `form` with no change of numbers. Not an exit row. Nothing reads their shape but the Narrator.
- Changing a known form on a Long Rest; dropping or wearing gear in a form: notes in `docs/PROGRESS.md`.
- New companions, or a new trade placed in a pack: Zoya and Stas (scope §4).
- A made hero's own words for an oath or a patron: §15 question 10.

## 12. PRs

`<id>` is the row id Yan files. Core PRs branch off `master` after the sync and merge with a merge commit; none stacks across the boxes (scope §7). `docs/PROGRESS.md`: this box writes in Classes, Feats, Spells and Rules Glossary; on a conflict, union by name and re-pad.

**Rules and kits (core, serial).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 1 | `core/new-trades-<id>-seeds` | The class seed and the spell seed with attribution; K1, S1 to S3 as tests; account files for the six classes in core; the Warlock's table fixed; the brief for a class PR in `CONTRIBUTING.md` | the sync; scope and design accepted |
| 2 | `core/new-trades-<id>-level-4` | Lv1, Lv2: ENG-50's core half, ENG-51 | the sync |
| 3 | `core/new-trades-<id>-light-extra-attack` | Li1, the Two-Weapon Fighting feat | 1 |
| 4 | `core/new-trades-<id>-weapon-mastery` | M1 to M12 on the base weapons core has; the Barbarian's, Fighter's and Paladin's feature | 3 |
| 5 | `core/new-trades-<id>-unconscious-deafened` | U1, U2, D1; Sleep, Blindness/Deafness | 1 |
| 6 | `core/new-trades-<id>-invisible` | V1; Invisibility, See Invisibility | 5 |
| 7 | `core/new-trades-<id>-after-the-roll` | A1 to A5 as a kit (a held die given by another; a die taken from another's roll; damage taken off a hit); Tactical Mind's Reaction removed | 1 |
| 8 | `core/new-trades-<id>-wild-shape` | W1 to W8 as a kit, tested on a bare creature given a form. First commit: one test, a level 2 druid as a Wolf | 5 |
| 9 | `core/new-trades-<id>-narrated-record` | N1 to N3; the narrated spells already in core that last get their effect | 1 |
| 10 | `core/new-trades-<id>-class-kit` | Each part the two pilot classes could not say in JSON and Lua; one PR per part if it needs Rust | 12, 13 |
| 11 | `core/new-trades-<id>-metamagic` | The ten options | 13 |

**Classes (core; serial in `docs/PROGRESS.md`, otherwise beside each other and beside the rules from PR 1 on).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 12 | `core/new-trades-<id>-ranger` | Pilot: the Ranger with the Hunter; in the body, what needed Rust | 1, 4 |
| 13 | `core/new-trades-<id>-sorcerer` | Pilot: the Sorcerer with Draconic Sorcery | 1 |
| 14 | `core/new-trades-eng-76-paladin-level-3` | ENG-76, level 4, Blessed Warrior, Divine Sense | 1, 4; §15 question 9 |
| 15 | `core/new-trades-<id>-warlock` | Invocations, Magical Cunning, the Fiend | 1, 10 |
| 16 | `core/new-trades-<id>-old-four` | Thaumaturge, Turn Undead; Arcane Recovery, Scholar, Ritual Adept | 1, 9 |
| 17 to 20 | `core/new-trades-<id>-bard`, `-druid`, `-monk`, `-rogue` | One class each | Things' first core PR; 10; and 7 (Bard, Monk), 8 (Druid), 4 (Rogue) |
| 21 | `core/new-trades-<id>-mastery-on-new-weapons` | `mastery` on the 19 weapons Things lands | 4, Things' first core PR |

**Spells (core, serial among themselves, beside the classes).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 22 to 26 | `core/new-trades-<id>-spells-<batch>` | Cantrips; level 1 data; level 2 data; level 1 narrated; level 2 narrated. Each spell joins the lists of the classes landed by then; S2 catches a miss | 1; 9 for the narrated two |

**The table, studio and app (serial).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 27 | `table/new-trades-<id>-pin-rules` | The pin after the rules; T1; the seeded bench of the Mill's two fights before and after mastery, in the body (scope exit row 6) | 2 to 9; the sync's own pin |
| 28 | `table/new-trades-<id>-level-4` | T5, T6: ENG-50's table half | 27 |
| 29 | `table/new-trades-<id>-costs-and-effects` | §7 rows 1, 4, 6 and 7 under Rule 1, with fixtures on classes already pinned (Second Wind's pool cost, a narrated cast that lasts, a sapped goblin); the `dm` paragraph and Dina's rule | 27 |
| 30 | `table/new-trades-<id>-policy-conditions` | T4, with seeded fights; existing fights play as before | 27 |
| 31 | `table/new-trades-<id>-trades-in-the-book` | H1 to H3: trades read from the templates present, the unfold, §10's trade lines with their objections and Vera's answer, the party table, the `player` parts and Russian names for all eight | 28; Zoya's and Stas's word on the table |
| 32 | `table/new-trades-<id>-pin-first-four` | The core pin for the first four trades | 11 to 16 |
| 33 | `table/new-trades-<id>-lore` | §7 row 5 with the Hunter fixture; T3; its seat line | 32 |
| 34 | `studio/first-four-new-trades` | Templates and figures for Paladin, Ranger, Sorcerer, Warlock | 31, 32; the art |
| 35 | `table/new-trades-<id>-lock-first-four` | The content lock: four new trades open; T7 | 33, 34 |
| 36 | `table/new-trades-<id>-pin-last-four` | The core pin for the last four trades and the spells; a Monk fixture (a pool cost, Deflect Attacks, a redirect) | 17 to 26 |
| 37 | `table/new-trades-<id>-forms` | §7 rows 2 and 3 with the Druid fixture; T2; §10's seat lines | 36 |
| 38 | `studio/last-four-new-trades` | Templates and figures for Bard, Druid, Monk, Rogue | 36; the art |
| 39 | `table/new-trades-<id>-lock-last-four` | The content lock: twelve trades; T7; the live scenes of exit row 9 in the body | 37, 38 |
| 40 | `app/sheet-form-and-pools` (nat20-app) | The sheet shows `form` and a pool cost, drawn against the canvas | 37 |

40 PRs: 26 core, 11 table, 2 studio, 1 app. The lycanthropes would be a 27th core PR. A pin and a lock move are separate PRs, as they are today.

## 13. Risks

1. **Wild Shape is the one new system here, and it replaces what every other rule reads** (Armor Class, three abilities, attacks, Speed, size, senses). If core cannot lay a block over a creature and lift it again, PR 8 becomes engine work nobody sized. Cheapest test: PR 8's first commit is one test, a level 2 druid as a Wolf with the Wolf's Armor Class, Speed and Strength and her own Hit Points and Wisdom. If it takes more than the kit, the Druid's trade opens last and the other seven do not wait.
2. **The classes are not data.** Cheapest test: the two pilots (PRs 12 and 13), reported as "what needed Rust". If both need more than one kit part each, Yan reprices before PR 15 opens.
3. **Things' first core PR holds four trades.** Rule H1 lets the other four open without it.
4. **Three things only a model can get wrong:** a narrated spell told beyond its words, a ranger's secret said in public narration, a druid's AI player trying to cast as a wolf. Cheapest test: three single scenes (exit row 9), before the close, not a full run.
5. **More offers in a fight mean more model calls** for an AI player who holds a die or plays a Monk. Measured in the live scenes against the 10-second p95; if it breaks, an AI holder's die follows rule A4 in a fight too.

## 14. Exit rows

The scope's eight, refined, and one more. Each names its lowest layer (decision 0080).

1. K1 to K3 hold for all 12 classes: every SRD feature of levels 1 to 4 is carried with its clause tests, told, or dropped with its taker: core test, no model.
2. S1 to S3 hold: every one of the 141 seed rows is landed and on its classes' lists, or held with its box; the closing PR reports "landed n, held m": core test, no model.
3. Every rule in §5's core tables has its test: core test, no model.
4. T7: every template present builds with every species and levels to 4 on `recommended`: table test, no model.
5. T6: each pregen at 2,700 XP reaches level 4: table test, no model.
6. The seeded bench of the Mill's two fights, before and after mastery reaches Bren, Torva and Kit, is in PR 27's body, and Stas has read it: test with no model, then a person.
7. T1 to T4 pass and §7's fixtures replay: table test, no model.
8. Vera has read §10, and the lines as merged carry her answer: a person (the fallback, in a cloud thread).
9. Three live scenes, all AI: a Druid who takes a form, a Bard whose die is rolled out of a fight, a Hunter at level 3 with her mark on a foe. In each, Dina's check has no flag of the new rule, and the leak scan is clean: a live run smaller than a full run.

Recommended, not a row: Stas makes a hero of a new trade on his iPhone and plays Scene 1.

## 15. Decisions for Stas

The scope's five, if answered the other way:

- Fewer than eight trades: fewer templates and figures; core is unchanged. Rule H1 makes it a matter of which templates exist.
- Invisible stays out: PR 6 goes; 72 spells, not 74; Things' Dust of Disappearance waits.
- No Metamagic: PR 11 goes; a Sorcerer's level 2 is Font of Magic alone.
- Hide comes in: not designed here; it is a box of its own on vision.
- Mastery only for made heroes: one class would play by two rules at one table. Not recommended and not designed.

Mine:

1. **This page stands on a scope that is Proposed.** My procedure says to stop until a scope is accepted; the thread asked for both on one branch. Recommendation: read the scope first.
2. **Out of a fight a held song is rolled on the first failure, with no question (rule A4)?** Recommendation: yes. The bard's choice, whom and before what, stays whole and comes back in the roll. Cost: the holder cannot save it for a later roll. The other ways are in decision 0153: nothing out of a fight (the song works only in fights), or a prompt out of a fight (a change to how every check is asked).
3. **Mastery kinds follow the weapons a hero carries, and only Push is asked, before the swing (rules M2, M3)?** Recommendation: yes. For nearly every hero the SRD's free pick has one right answer, the weapon in hand. Cost: nobody masters a weapon they do not carry, and Cleave picks its own second target. The other way is a prompt at the build, at every Long Rest and after every hit.
4. **A narrated spell carries its own words and leaves a named effect while it lasts (rules N1 to N3)?** Recommendation: yes; one small core PR and one optional field.
5. **What a feature reveals lives on the knower's own sheet (`revealed`), for Hunter's Lore and Divine Sense?** Recommendation: yes. The other way both are dropped with a note, because telling them in narration breaks Rule 3.
6. **A player's seat hears of an effect their own act laid on another creature?** Recommendation: yes. Without it a sapped goblin and a spent song are seen only by whoever owns the target.
7. **A trade is offered the day its template and its look's figures are at the lock (rule H1), the first four before the last four?** Recommendation: yes. With figures by look (H0, decided), Paladin, Sorcerer and Warlock need no drawing; the other way all eight wait for the 104 figures and for Things.
8. **The party table of §4 answer 6**, after Zoya's read. Recommendation: as drawn; Zoya's read (§16) keeps the Bard in Ilsa's seat, because the scope's litmus line and the retold moment need Kit beside the Bard. The one I was least sure of is the Bard in Ilsa's seat; in Kit's seat the company keeps its wizard and loses Kit for four trades of twelve.
9. **ENG-76 says "after the Mill is played with Kit at level 2".** Does that hold the core PR for a Paladin's level 3, or only Kit's own level 3 build? Recommendation: only Kit's build. Otherwise the Paladin trade waits on your play.
10. **Four questions for Zoya and you, which I do not draft.** (a) A made Paladin at level 3: are the words sworn the SRD's three tenets as written, in the party line (my default, decision 0151's rule), or the player's own? (b) Who lends a Warlock their power in Wend, before one reaches level 3? (c) Does Divine Sense find the Lodger? The engine finds only creatures a scene places; a thing a scene only tells is found if its text says so. (d) Turn Undead and the Lodger is on the board already. Zoya answered all four (§16): (a) the player's own words, asked in the arrivals book, since the clerk's Paladin line already promises to copy the word out (her pick 1 of 3); (b) nobody the world names, and the sheet shows the SRD label Fiend Patron (her pick 4 of 5); (c) no, not in Chapter 1, and Divine Sense's consecrated-places clause is dropped until a pack hallows a place; (d) the Narrator never suggests it, a player who tries gets the engine's answer. Recommendation: take her picks.
11. **Rules I follow where CLAUDE.md is silent; say no to any.** (a) The fork may hold numbers-and-names SRD excerpts of classes and spells under `core/tests/data/`, as it holds the monsters'. (b) A class's account lives in its own test file, never in the class file. (c) A class PR has no `core/src/`. (d) A fact a feature reveals to one hero goes on that hero's sheet and never on the observed view of the creature it is about. (e) A pin PR carries the tests that prove the pin.

## 16. Zoya and Vera

Both read the draft on 2026-12-24 in the cloud thread, through the fallback agents (repo `.claude/agents/` bodies). Vera was given §10 alone, without its preamble or the note for the thread; Zoya was given §4 answer 6, §10 and §15 question 10. Their answers are quoted verbatim below (decision 0069). What the thread changed after them: the retold moment of §1 (no miller in the Mill, and Kit does not lie), the cost line of §4 answer 6, the bard's seat line in §10, and §15 questions 8 and 10. The rest is owed to the PRs that add the lines:

- Vera's questions on the song's die (what it is, how long it keeps), on level 4 (the page shows the score before and after), on "keep him where he is" (Push's second label), on the ranger's mark (the line says what the hunter saw, not what the mark "tells"), on the Druid who falls with no blow seen, and on the beast that is told off for trying to cast; and the clerk's refrain "Just as you say" on all eight lines.
- Zoya's board rows and her contradictions 1 and 4 (who holds the pen on Ilsa's routes; director's notes that name a companion who may be absent), and the amendment A1 in her queue.

### Zoya's board check

> I read §4 answer 6, §15 question 10 and §10 of the New trades draft against the bible, the lore and the four companion cards. I also checked them against creation design §6.1 to §6.3, decisions 0149 and 0151, the scope's litmus, and the Odda and Fenn decks and Mill Scene 6, which name companions. I wrote no file and no line a player sees. The card and pack tests have nothing of mine to apply to. §10 still needs Vera's read, and the Warlock line should go to her after this read.
>
> **1. The party table.** Rule H2 holds on all twelve rows. After every swap there are two companions with a d10 or d12 Hit Die, someone who restores Hit Points, and a caster. On Kit's three routes the only healer is the human, as it already is for a Cleric. The party of four works for the Mill.
>
> Who leaves is believable for all four. No scene line says "we lost our X", so the hero's trade never enters the fiction. Believability is about the person who leaves, not the trade.
> - Bren (Fighter, Ranger): his own goal covers it: "until something better than guard work comes along". Holds.
> - Torva (Barbarian, Monk, Rogue): holds only if the show pays better than guard work, because the farm money is her one want. One clause is owed.
> - Kit (Cleric, Paladin, Druid): the strongest of the four. A show gives him an audience every night, and he plays the knight.
> - Ilsa (Wizard, Sorcerer, Warlock, Bard): a wagon passes through every place she wants to write about. A red dragonborn who owns a red dragon is a joke that works in both languages.
>
> Bard row: keep the Bard in Ilsa's seat.
> - The scope's litmus line 3 ("I sing to steady Kit before he swings") needs Kit beside the Bard. So does the design's own retold moment in §1. In Kit's seat, neither can happen.
> - H2's own rule points to Ilsa: a bard fights from the back line as a caster.
> - Kit with a Bard is trouble with a stake. Kit wants his name sung, and the Bard decides whose name the song carries. The clerk's Bard line ("they'll remember who was singing") already sets this up.
> - Kit stays away on only 3 of 12 routes. He is the companion with the most written about him.
> - Cost: Ilsa becomes the most frequent leaver (4 of 12).
> - Risk, not a break: Kit's card makes him "the company's voice". Beside a human Bard he may take the talk the player chose that trade for (Story-space 1). Exit row 9's Bard scene is all AI and won't show this. If Stas plays the recommended Scene 1 on his iPhone, he should play a Bard.
>
> Contradictions, each with the smaller fix:
> 1. Who reads and writes on Ilsa's routes. Creation design §6.1 says "on the Wizard's route Maren writes, slowly". That contradicts §6.2 (Maren is in no party) and the lore ("Holt, Ulf and Maren took their own roads… no scene invents it"). It now covers four routes. Fix: on Ilsa's routes Kit holds the pen and reads aloud; the lore already says he "reads quickly and well". This is Stas's call.
> 2. "A hero who heals never travels with Kit" is false. The Bard and the Ranger both have Cure Wounds and travel with Kit. Fix: "a Cleric, Paladin or Druid never travels with Kit".
> 3. "Kit was lying to the miller" (§1) is wrong twice. No miller is on stage in the Mill. And Kit does not lie: his card says he "offers exactly what he says". Fix: give the moment a person the Mill actually has, with Kit choosing his words rather than lying.
> 4. Director's notes name companions who are absent on some routes: three in Odda's deck, six in Fenn's. This was already true with four trades; New trades widens it. Each should read "if X rides with you", as Mill Scene 6's "Bren, else the first living character" already does.
>
> **2. The four story questions.**
>
> (a) A made Paladin's oath words at level 3: the player's own words, never the SRD tenets.
> - Story-space 22: a character is held to the words they swore, never to what their calling is supposed to be. Guardrail 8 also applies: an oath written for them is a line for the human's character.
> - Decision 0151 names this exact case among its reasons to revisit: "when New trades lets the clerk write a paladin, who needs words of their own".
> - The clerk's Paladin line already promises "I'll copy the word out in full". If the visit never asks for the word, that promise is broken (Story-space 18).
> - Devotion supplies the rules; the words are the player's. If they give none, there is no oath line, and they are held only to what they did or promised (0151).
>
> For Stas: 1. The arrivals book asks for the word. This is my pick: the line that promises it is already written. 2. The level-up page at level 3 asks for it. 3. The SRD tenets as a default. This is against Story-space 22 and would need an amendment; I do not propose one.
>
> (b) Who lends a Warlock power in Wend: nobody the world names.
> - World 2 applies: the world knows a thing exists, not what it is. The Narrator never names, describes or voices the lender. It never ties the lender to the Hollow King, the barrows, Embra or the Council.
> - Whatever the player says about the lender belongs to the player. A named lender living in Wend would be a new person, so that is Stas's decision and not something I draft.
> - At level 3 two rules pull against each other: World 2 (keep it off the map) against Guardrail 2 (the SRD is the world). The SRD subclass is the Fiend Patron, and a label on the sheet says what the lender is.
>
> For Stas: 4. The sheet shows the SRD name. This is my pick: it is a rules label, like "Oath of Devotion" on Kit's sheet, and the Narrator still says nothing beyond the player's words. 5. The label stays inside the engine.
>
> (c) Does Divine Sense find the Lodger? No, not today.
> - Divine Sense comes with Channel Divinity at level 3, after the Mill. A Paladin in the prologue cannot use it.
> - The next meeting is the Midwend stop in The Way Back, which is owed and not yet written. There the Lodger is a body, not a creature a scene places. The engine finds nothing, and the scene text says nothing more.
> - This settles only that he does not walk now. "Something kept him" stays open.
> - What he is remains Stas's call. One limit I'd hold the later story to: it may make him rise, as a change that arrives, but never make him have been undead all along. This is in the amendment queue below.
> - No scene or deck in Wend places a Celestial, Fiend or Undead. So H3's "knowing what stands behind a door" always answers nothing in Chapter 1. The Paladin's H3 line should be "the words sworn" alone.
> - As I read SRD 5.2.1, Divine Sense also detects consecrated and desecrated places and objects, as Hallow does; Lev should confirm on the paladin page. §6 has no record for that clause. If it is marked `told`, the Narrator decides which of Embra's mile shrines are holy, and that puts the gods on the map (World 2). It should be `dropped: none` until a pack says a place is hallowed.
>
> (d) Turn Undead and the Lodger.
> - Turn Undead arrives at level 2, at the wagon in Scene 6, after the Lodger's scenes. In the prologue it cannot reach him.
> - The board row's wording "never pointed at him" cannot bind a player (Story-space 10 and 19). Reword it: the Narrator never suggests it. A player who tries gets the engine's answer, nothing in range, and the reaction of the people there.
> - Jessa is the hot version: she is saving to buy him and watches a stranger try to drive her dead man off.
> - The row stays on the board for his later story, under the same limit as (c).
>
> **3. The Warlock line, "your name is in another book already".** Yes, it adds a debt, and the bible allows it. It tells the world nothing it must explain, and the joke is at the clerk's expense (his hand is neater), not the hero's.
> - W1, the line plays once before level 3. This is Vera's rule for the thirteen origin lines, applied to the trade lines. Carrier owed: a variant of prologue Scene 2 on Warlock routes. The newcomer's mark goes under the company's paper, read to the last line, and on that route Kit stands at the gate, the man who signed the lord's sheet unread. Problem block: who wants what: Kit wants to know what else the newcomer's name stands under before it goes under his. What resists: the answer is the player's alone. No roll (Story-space 20), nothing revealed, no deed.
> - W2, who holds the other book. Struck as a story, with the reason: World 2 keeps it off the map, and W1 pays off the line.
> - It is the only one of the eight lines that tells the hero's past instead of what the town will do. It is inferred from the player's own word "lent", not the guessing Stas cut on 2026-12-19, so it stays.
> - In Russian, «твоё имя уже есть в другой книге» reads more directly as the devil's book than the English reads as a ledger. With the Fiend at level 3 that fits, but the Russian says more. Send Vera both languages.
>
> Board rows from this read:
>
> | Setup (where) | Pay-off | Carrier |
> |---|---|---|
> | Paladin line "copy the word out in full" (book) | the word is asked and stored as `oath`; the Narrator holds them to it | owed |
> | Warlock line "another book" (book) | prologue Scene 2, Warlock variant | owed (W1) |
> | Who holds the other book | ~~struck~~ by World 2 | none |
> | Monk line "search you longer" (book) | Scene 2, the watchman | owed variant |
> | Druid line "description twice" (book) | Scene 2, the two drawings | owed variant |
> | Sorcerer line "ask first where you were" (book) | Scene 3, Hannah's question, `told_hannah_*` | paid |
> | Bard line "remember who was singing" (book) | the seat line names the bard on a success; nothing names her on a failure | owed (the failure half) |
> | Ranger line "nobody to drink with" (book) | Scene 3, the bar | owed |
> | Rogue line "first, every time" (book) | not found | owed |
> | The pen and the reading on Ilsa's 4 routes | Kit (proposed) | owed |
> | Each leaver's reason, and the lore's "until this autumn" | the lore clause | owed |
> | Absent companions named in Odda's and Fenn's notes | "if X rides with you" | owed |
> | The Lodger: Divine Sense and Turn Undead | The Way Back's Midwend stop | owed, under A1 |
>
> Amendment queue, A1. Policy: "A later story may change what a person or thing is, never what the engine already told a player it was." Why: a feature's answer is the engine revealing something (Guardrail 1), and a story that rewrites it makes the engine a liar. It blocks no page now; it is a limit on the later Lodger pack.
>
> Codes for Stas: 1, 2 or 3 for the oath; 4 or 5 for the Fiend label.

### Vera's read of §10 (before the bard's line was changed)

> 1. What I understood
> At the gate a clerk asks what I do for a living. I pick a sentence that describes me, and the clerk writes it down with a dry remark. Later at the table my friends help me. The bard's song gives me one second chance. The druid turns into a wolf. My blows do small extra things to the goblin. At "level 4" I choose what got better. Next I would pick "I find those who don't want to be found" and see who I am at the table.
>
> 2. What I would ask aloud
> - "The Fighter rolls your inspiration die." What is an inspiration die? Why is the Fighter rolling it? A moment ago it was the Bard's song, and it was my lock. I thought "die" meant a dice, but whose, and why is it his?
> - "Roll the Bard's die" / "Keep it for later". So the song is a die? If I keep it, how long does it last? Until I forget?
> - "Your hero reaches level 4." Level of what? Where did 1 to 3 go?
> - "Strength, Dexterity, Constitution, Intelligence, Wisdom, Charisma". Better by how much? "The same again is allowed." Does it matter if I pick it twice? I can't see any numbers, so I can't tell what I'm choosing.
> - "Club: keep him where he is". You hit a man with a club and he stays where he is? Do I hold him? Pin him?
> - "Your mark tells you". What mark? Did I paint something on the goblin? How does a mark "tell"?
> - "The Druid is unconscious". Why? I never saw anyone hit the wolf.
>
> 3. Where I became a passenger
> At "Roll the Bard's die / Keep it for later". I didn't know what the die was or what I'd be saving it for, so I'd press "Roll" just to get it over with. On the level 4 page I'd press "Wisdom" twice because it sounds like me, not because I understood anything. I would not close the laptop yet.
>
> 4. Where it got dull
> Nothing dull at the gate, but my ear stumbled. "Just as you say" / «Так и запишем» opens all eight replies. Read in a row, it's a refrain from a clerk who has only one stamp. Maybe that's in character, but by the fifth I was hearing the stamp and not the man. I read "The failure became a success" twice because it says again what the line before it already said.
> What made me smile:
> - "For the second, come in on four legs and hold still." / «не вертись»
> - "Under 'carries' I put: nothing. They'll search you longer than anyone"
> - "You'll have work, and nobody to drink with after it."
> - "I don't ask whose hand it's in; mine is the neater."
>
> 5. Where I stopped believing
> - "You see, and then the bard sees" followed by "The Fighter rolls your inspiration die." The bard sang to me, I failed at the lock, and suddenly the Fighter's hand is on my luck. I pictured the bard smiling, and instead a man with a sword I hadn't seen nearby is touching my dice.
> - "The Druid takes the shape of a wolf." then "You can't cast spells in a beast's shape." She has kept this shape for years, surely. A wolf doesn't try to say words and get told off by the page. It reads like a prop being corrected, not a body.
> - "The wolf's shape falls away. The Druid is unconscious." Nothing struck her, at least not that I saw. A wolf that falls yelps and twists. Here the fur just disappears like a coat off a hook.
> - "Club: keep him where he is". A heavy blow moves a body. Hearing that a man takes a club and stays put sounds false.
> - "Your mark tells you: poison does nothing to the goblin, and it fears fire." A hunter learns what a beast fears by watching it flinch from the torch. Here the knowledge just arrives, from a mark that has no eyes.

## Sources

- `docs/scope/new-trades-scope.md`; `tasks/new-trades/milestone.md`, `ENG-74.md` to `ENG-76.md`; `tasks/backlog/ENG-50.md`, `ENG-51.md`; `tasks/own-hero/ENG-55.md`; `docs/roadmap.md`, "SRD tier 1"; CLAUDE.md Rules 1 to 9; decisions 0080, 0083, 0119, 0121, 0147, 0149, 0150, 0151; `docs/design/creation-and-prologue-design.md` §4.1 to §4.4, §4.9, §6.2; `docs/design/trickster-paladin-design.md` §3, §4; `docs/design/srd-bestiary-design.md` §5, §7, §11.
- SRD 5.2.1 in the project's shared files: `dnd-wiki/wiki/classes/` (the twelve classes and subclasses), `equipment/weapons.md` (Light, Mastery Properties, the Weapons table), `conditions/unconscious.md`, `deafened.md`, `invisible.md`, `spells/sleep.md`, `feats/`; the recount `srd-coverage/new-trades-spells-2026-12-24.csv` and the list `tier1-classification-2026-12-11.csv`.
- Fork `master` 94782d6: `assets/registries/classes/warlock.json`, `subclasses/`, `spells/unseen_servant.json`, `shield.json` and `shield.lua`, `actions/fighter/tactical_mind.json` and `.lua`, `feats/ability_score_improvement.json`, `effects/conditions/`, `effects/monster/satyr_hooves_push.json`, `monsters/`; `core/src/components/level_up.rs`, `actions/action.rs`, `items/equipment/weapon.rs`, `core/src/systems/movement.rs`; `docs/PROGRESS.md`.
- This repo: `crates/nat20-api-server/src/template.rs`, `adapter/choices.rs`, `adapter/game/level_up.rs`; `crates/nat20-table/src/made_hero.rs`, `prompts.rs`, `seat_views.rs`, `ru/options.json`; `crates/nat20-api-contract/src/state.rs`, `events.rs`, `vocab.rs`; `contract/protocol.md` §3, §4.3, §5; `arrivals/lines.json`; `prompts/player.md`.
