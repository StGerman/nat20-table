# Your own hero, and the road to the Mill

Status: Proposed, design only. No task rows and no code until Stas accepts it. Decision: 0119 (Proposed). Round 2 (2026-12-10 17:29Z): Stas answered round 1 and widened it (§1); this text replaces round 1's §4 to §9. Round 3 (18:03Z): he answered round 2's eleven questions (§1, §8). Round 6 (18:33Z, 18:37Z): the kobold, the hobgoblin and the satyr come in as peoples on his direction, and he asked about a forged people (§4.2); eight questions in §8.

## 1. What Stas asked (thread, 2026-12-10)

«А давай подумаем над созданием персонажа и онбордингом-обучением, что-то типа кампейна до мельницы, где мы прокачаем героя до третьего уровня.»

Three linked things: the player makes their own hero; the first hour teaches the game without a tutorial screen; a short run of quests before *The Silent Mill* levels the hero up.

Round 2, Stas (17:29Z), in his words, one line each:
- «Давай сделаем все основные расы… мы же можем играть даже за гоблина»: every main species, the goblin too (§4.2).
- «Можем начать только с героя и дальше встречать сопартийцев… это даст нам возможность быстрее качать опыт»: the hero starts alone and meets the company on the way (§5).
- «Подумай про карту мира и откуда и куда мы двигаемся… пролог Morrowind… или римворлд-лайк»: a route on the Wend map (§5.1).
- «Мы хотим выдавать сбалансированную партию… сопартийцев на базе недостающих ролей»: companions fill the roles the hero leaves (§5.2).
- «Давай сразу пачку предысторий»: a batch of origins (§4.3).
- «Да, опыт за конец квеста»: story XP, yes.
- «Какого уровня у нас сейчас герои и спутники, нам надо догнать их до состояния мельницы»: the Mill's state is level 2 (§5.3).
- «Давай силуэты, картинка после»: silhouettes now, portraits later.
- «Сейчас только дизайн.»

Round 3, Stas (18:03Z), on round 2's questions:
- Species: he asked which nine and whether the goblin isn't an SRD player species (answered in §4.2).
- «Берём зрение в скоуп»: vision comes into scope (§4.4).
- Levels (1 to 2, level 3 at the Mill's end): «Согласен».
- The one who shares the hero's trade left this autumn: «Согласен».
- «Отряд сам составляет бумагу - всегда новое правило лора»: the company writes its own paper; a new rule of the lore (§5.1).
- The newcomer's sleeve: «Пустой».
- The hot origins: «Точно оставить, чем горячее тем лучше».
- Alert and Magic Initiate: «обязательно».
- «Пролог проходят все новые игроки. Если выбираешь готового, можно пропустить.»
- The clerk who never looks up: «Оставляем!»

Round 4, Stas (18:09Z):
- On "in Darkness a creature without Darkvision fights as Blinded": «Мне не нравится, какие есть ещё варианты?» (§4.4, options).
- On the goblin as our own species: «А давай подумаем, какие ещё расы нам могут быть полезны, и их стоит добавить?» (§4.2, "Others we could build").
- The company's paper: «Да, каждого контракта» (§5.1).

Round 5, Stas (18:19Z):
- Darkness: «SRD как написано» (§4.4, option A).
- «Гоблина как нашу расу оставляем, и отдаём Зое Кобольда, Сатира и Хобгоблина»: the goblin stays; Zoya read the three the same evening (§4.2).

Round 6, Stas (18:33Z), on Zoya's read of the three, and 18:37Z:
- «Кобольды они же драконопоклонники и живут в пещерах, есть даже легенда, что могут переродиться в дракона, посмотри другой DnD лор, как именно их вписывают, и оставь зацепки для будущих сюжетов.»
- «Хобгоблин я бы оставил как народ из-за гор, где из-за гор нам объяснять не надо, может быть как-то связаны с Hollow King, но это не точно.»
- «То же про Сатира: народ из страны или даже мира фей, что за мир или страна оставляем как зацепку по типу "hollow king".»
- A link to another app's list of races (238 races and subraces from every published book, 2014 and 2024; ours stays the SRD's, Rule 7) and «и что по кованным у нас?»: §4.2, "A made people".

All three are in as peoples (§4.2, "The three peoples"). Zoya's round 5 "satyr never" and "hobgoblin later" are withdrawn.

## 2. What this changes in scope (said plainly)

| Rule today | Where | After this design |
| --- | --- | --- |
| Character creation is out | `CLAUDE.md` Scope, demo scope §5, living-world scope §4 | **In**, for the human's hero |
| Level-up is out | demo scope §5 | 2 → 3 is in since Milestone 9 (decision 0060). This adds **1 → 2** |
| Long rests are out | demo scope §5 | In since Milestone 9. Nothing new |
| Vision and darkvision are out | demo scope §5, living-world scope §4 | **In** (Stas, round 3): light and Darkvision, the narrow cut of §4.4 |
| Hide and Stealth are out | demo scope §5, living-world scope §4 | **Still out.** The halfling's Naturally Stealthy and the Hide half of the goblin's Nimble Escape are written on the sheet in words and do nothing |
| "SRD is the world, no exceptions" (bible, Stas 2026-11-06) | storytelling bible, Why | Four species of our own, each asked for by Stas and each built only from SRD pieces: goblin, kobold, hobgoblin, satyr (§4.2) |

The demo scope is frozen and stays so. A new scope doc (`docs/scope/your-own-hero-scope.md`) needs Stas's agreement before rows; `CLAUDE.md`'s Scope gets one line pointing to it.

## 3. What exists (main 61274d8, core pin a17ac1f)

- **XP and level-up run end to end** (protocol §4.14, Milestone 9): fights award SRD XP, `level_up` / `answer_level_up` walk core's prompts with a `recommended` pick; the roster carries level, XP and picks between sessions.
- **Levels today:** all four pregens (Bren, Maren, Ilsa, Torva) are **level 2**, and *The Silent Mill* is budgeted for four level 2 characters (demo scope §3). Level 3 is built in core for all four classes, one subclass each.
- **Level 1 builds:** the pregen loader builds a character from level 1 up through core.
- **What core has to make a hero from:** classes Fighter, Cleric, Wizard, Barbarian; species **Human and Dragonborn only**; backgrounds Acolyte, Criminal, Sage, Soldier, **only Soldier working** (the other three carry a placeholder feat: Alert and Magic Initiate are missing).
- **XP is only for fights.** SRD 5.2.1 puts level 2 at 300 XP per character; XP is "awarded by the Game Master" for overcoming challenges and completing adventures. Stas: story XP at a quest's end, yes.
- **Where a hero lives:** decision 0116's `characters/<id>/` (`build.json`, `character.md`, `face.jpg`); who sits is the table's choice.
- **The freeze** (0118): table code lands in Rust, after the cutover (about late January).

## 4. Making the hero

### 4.1 The questions, in the fiction

Morrowind's census office is the model: the questions are a clerk's, inside the story. Every ship into Saltmouth Firth waits under the harbourmaster's tower on Cork Island (lore), and every stranger is written into the arrivals book there. The hero's first page is that book, in the title-page layout Stas picked for sign-in (T2). Each question is in «ты», has a pick pencilled in, two or three others, and room for own words. Everything a first-timer can't judge (ability scores, skills, spells, gear) comes from the class template; the sheet shows it afterwards in words.

| # | The clerk asks (EN / RU) | Picks | Writes |
| --- | --- | --- | --- |
| 1 | "Name, for the book." / «Имя, для книги.» | own words, or 3 short names | `names` |
| 2 | "How should the story speak of you?" / «Как о тебе рассказывать?» | he / she / they · «он» / «она» | pronouns |
| 3 | "What are you?" / «Кто ты?» | 10 lines, one per species (§4.2) | species |
| 4 | "What's your trade?" / «Чем зарабатываешь?» | 4 lines, one per class (below) | class template |
| 5 | "And before you came here?" / «А до того, как попал(а) сюда?» (the verb from q2) | 12 origins (§4.3), or own words | background + `character.md` body + where the prologue finds you |
| 6 | "What do people see?" / «Что видят люди?» | own words, or skip | `look` |

The four trades (round 1, Vera and Zoya fixes in):
- "I stand in front and hold the line." / «Я встаю впереди и держу удар.» → Fighter
- "I keep the others alive, and keep faith." / «Я не даю своим умереть и держусь веры.» → Cleric
- "I know words that bend the world a little." / «Я знаю слова, которые чуть-чуть гнут мир.» → Wizard
- "When the fight starts, nobody holds me back." / «Когда начинается драка, меня не удержать.» → Barbarian

**Skip it all:** "Play a ready-made hero instead: Bren, a sergeant of hired blades" / «Играть готовым героем: Брен, сержант наёмников» seats today's pregen at the Mill (Vera, round 2: "which company? Am I in a company?").

### 4.2 Species: the nine of SRD 5.2.1, and four of our own

SRD 5.2.1 has nine species. Core has two. Each line below is what the clerk's book shows (one plain line, no rules word); the right-hand columns are for the fork (Rule 6).

| Species | The line (EN) | In the Wend | Fork work | Sees in the dark (§4.4) · inert while Stealth is out |
| --- | --- | --- | --- | --- |
| Human | "Like most people anywhere." | most of the valley | done | no |
| Dragonborn | "Scaled, with a dragon's breath in your chest." | Ilsa | done | Darkvision |
| Halfling | "Small, light on your feet, and luck tends to like you." | the Corrins, the road folk | S: Brave, Luck, Nimbleness | no · Naturally Stealthy inert |
| Dwarf | "Short, broad, and hard to put down." | from over the sea | S to M: Dwarven Toughness, poison resistance, Stonecunning | Darkvision |
| Orc | "Big, and you get back up when others stay down." | from over the sea | S: Adrenaline Rush, Relentless Endurance | Darkvision |
| Goliath | "Head and shoulders above everyone, with a giant somewhere in the family." | from over the sea | S to M: one giant ancestry, Powerful Build | no |
| Elf | "You live long, sleep lightly and see in the dark." | from over the sea | M: lineage spells, Fey Ancestry, Keen Senses, Trance | Darkvision |
| Gnome | "Small, and very hard to fool." | from over the sea | M: Gnomish Cunning, lineage spells | Darkvision |
| Tiefling | "Horned, with something old and not quite human in your blood." | from over the sea | M: legacy spells, resistance | Darkvision |
| **Goblin** (ours) | "Green-skinned, sharp-toothed, and people look at you twice." | the hills; a goblin hero comes by origins 4 to 6 only | S: our overlay species `nat20_demo::species.goblin` | Darkvision · the Hide half of Nimble Escape inert |
| **Kobold** (ours) | "No taller than a child, scaled, squinting at daylight; your people call a dragon kin." | the firth's night crews; the caves under Dancers' Cape | S: overlay; Small, Darkvision, Pack Tactics, Sunlight Sensitivity (SRD Kobold Warrior) | Darkvision · Sunlight Sensitivity bites only once E11 can tell sunlight from other Bright Light |
| **Hobgoblin** (ours) | "Tall kin of the goblins, and you keep step with whoever stands beside you." | from beyond the mountains | S: overlay; Medium, Darkvision, Pack Tactics (SRD Hobgoblin Warrior) | Darkvision |
| **Satyr** (ours) | "Goat-legged and fleet, from a country on no map, and magic rarely takes hold of you." | from Behind the Door | S: overlay; Medium, Speed 40 ft., Magic Resistance (SRD Satyr) | no |

- **Which nine, and why nine** (Stas, round 3): SRD 5.2.1's "Character Species" chapter lists exactly these: Dragonborn, Dwarf, Elf, Gnome, Goliath, Halfling, Human, Orc, Tiefling. The 2024 Player's Handbook has a tenth, the Aasimar; it is not in the SRD, so Rule 7 keeps it out.
- **All ten, in two core PRs:** the S tier first (Halfling, Dwarf, Orc, Goliath, Goblin), the spell lineages second (Elf, Gnome, Tiefling). Lineage spells need their cantrips in core; the second PR is the larger.
- **The goblin is not an SRD 5.2.1 player species** (Stas asked in round 3). The SRD has goblins only as monsters: Goblin Minion, Goblin Warrior, Goblin Boss. A playable goblin exists in a Wizards book outside the SRD, and Rule 7 forbids its text. So ours is built only from SRD pieces, and the rules stay SRD: Small, Darkvision 60 ft, and **Nimble Escape** as the SRD 5.2.1 Goblin Warrior has it (Disengage or Hide as a Bonus Action; Hide does nothing while Stealth is out). Our own text, CC-BY-4.0, in our overlay, not core's registry (Rule 6: adventure-only content). It is an addition the SRD does not make ("ours only adds", the bible's guardrail 2), the first of four: kept on Stas's word in round 5, joined by three peoples in round 6.
- **Others we could build the same way** (Stas, round 4). The test for a species of our own: every trait is on an SRD 5.2.1 stat block; none needs a rule that is out of scope; the Wend has, or can be given, a people behind it; and it gives a seat the nine don't. Against the SRD's 330 stat blocks:

  | Candidate | SRD pieces | Verdict |
  | --- | --- | --- |
  | **Kobold** | Small, Darkvision, Pack Tactics, Sunlight Sensitivity (Kobold Warrior) | **In** (Stas, round 6). The one species that plays the light: daylight is against it, the dark and a friend at its shoulder are for it |
  | **Hobgoblin** | Medium, Darkvision, Pack Tactics (Hobgoblin Warrior) | **In** (Stas, round 6). Pack Tactics with no drawback is stronger than any SRD species' trait (§8 q5) |
  | Bugbear | Abduct, Grab | No: built on grappling, which is out |
  | Merfolk | Speed 10 ft. on land, Amphibious | No: can't walk the road |
  | Centaur, Minotaur | Large | No: Large heroes break the maps and the party |
  | **Satyr** | Magic Resistance, Speed 40 (Satyr) | **In** (Stas, round 6). Magic Resistance is stronger than the nine (§8 q5) |
  | **A made people** | Constructs: every SRD one is immune to Poison damage and to Charmed and Poisoned; Darkvision on six of the nine; the Flesh Golem's Aversion to Fire | **Asked by Stas, round 6; open** (below, §8 q7) |
  | Gnoll | a Fiend in the SRD; Rampage | No: the SRD makes it a fiend, not a people |
  | Grimlock | Blindsight | No: outside vision's cut |
  | Aasimar and other book species | not in the SRD | No: Rule 7 |

  In the Wend a seat is made more by a people than by a species: customs are per people (the valley, the Corrins, the Free Host, the hill bands, Saltmouth, the far ports), and the twelve origins already seat a human among any of them. A new species earns its place only when a people stands behind it.

  **The three peoples** (round 6: Stas's direction, Zoya's page; quoted in full in the PR). Each has a "where from" that is a hook like the Hollow King: named, pointed at, never explained and never confirmed by the Narrator. One comes from the west (the sea), one from the east (the mountains), one from no direction at all (a door), and no mountain is drawn. Each arrives as one stranger, the hero; only the kobolds have a place in the Wend, and it is in the firth, not up the valley.

  What was looked at for "how other D&D lore seats them": SRD 5.2.1's stat blocks, public-domain folklore (the German mine kobold that cobalt is named after; Hob or Puck; the Greek satyr) and two secondary summaries of the kobold's history in the game (from goblin-like raiders in the 1970s to trap-making, dragon-serving cave folk from the third edition on). No Wizards book and no D&D Beyond page was opened, and nothing below quotes a published setting. The legend that a faithful kobold is reborn as a dragon is Stas's; it was not verified in a source that day and does not need to be: here it is the kobolds' own belief.

  - **Kobold** («кобольд»). Lore, as the valley tells it: "Kobolds work the firth's lighters on the night tides. They are small and scaled and squint in daylight. By day they sleep in the caves under Dancers' Cape, below the lord's gallows, where nobody else goes down. Saltmouth pays them by the load, and shuts its gate on them at dusk all the same. They came over the sea from caves of their own. They say they work for a dragon: the best part of their pay is sent home to its hoard, and the crew lives on the rest. They say a kobold who serves the dragon faithfully is born again as one. Nobody in Saltmouth has seen it happen. The kobolds say that is because nobody in Saltmouth has seen a faithful kobold."
    - Zoya kept her round 5 night crews and joined them to Stas's caves: the crews are the one place a kobold stands among its own in the Wend, and they are paid out of the salt duty the lore already names.
    - Hooks. **K1** (safe now): the crews work the hours when the island's watch drinks, so the watch takes every kobold for a salt runner; pays off in a salt-flats quest the `old_channel` margin note already owes. **K2** (safe now): kobolds take their drowned back from the quarantine yard and row them out to sea at night; the rebirth legend as a custom, nothing shown. **K3** (Stas's yes): on the quay a kobold crew bows to Ilsa, or will not work a lighter with her aboard; she writes it down and does not bow back.
    - Never answered: whether the dragon exists; where the home caves are; whether a faithful kobold comes back (no resurrection, never shown); what Ilsa is to them.
    - A kobold hero: any origin; hottest are 4 and 6, the salt runners. Owed: Mill Scene 1 (the woman at the well looks at the hero's feet, after Abel's "small clawed footprints"); Scene 5 (putting the lantern out blinds everyone but the hero); prologue stop 2 (the gate shuts on kobolds at dusk: does the company sleep outside with them); Ilsa's card (her one awkward question about the dragon); Bel Corrin's card (Tam asks when the hero turns into one).
  - **Hobgoblin** («хобгоблин»). Lore: "Hobgoblins come from beyond the mountains. The valley has no mountains and says it all the same. Ask a hobgoblin which mountains, and they point east, past the hills and past nobody's land, and do not argue. People say they are kin to the goblins: taller, and drilled. They march in step, keep rank even at supper, and hire out by the company, banner and law together. To the valley a hobgoblin is a goblin that grew. To a hobgoblin, a goblin is a hobgoblin nobody drilled. The hill bands say they have no kin that tall."
    - Hooks. **H1** (Stas's yes; his "maybe the Hollow King"): Snitt in Scene 4 and Gritch in Scene 5 take a hobgoblin hero for the Hollow King's collector; the goblins don't know the truth either, so nothing is confirmed, and the player decides half-blind whether to play along. **H2** (Stas's yes; adds a line to the war): a company that marched in step came over the Snake's Head from the east and held one of the breaches; the lord's men say it fought for the Free Host, the Free Host say it fought for the lord. **H3** (safe now): hobgoblins say a company that gives back its banner has died; the Undersigned gave theirs back, so at the company's paper Torva or Bren asks once what banner the hero served under.
    - Never answered: which mountains; who hired the company at the breach; any link to the Hollow King beyond the goblins' fear.
    - A hobgoblin hero: origins 1 to 3 fit as written. "Led by the strongest goblin that can keep it" holds: he is a stranger to every band (`kin_before_strangers`) and can never take one. Owed: the hills deck's `goblin_scouts` and `goblin_ambush` notes (a stranger, not kin).
  - **Satyr** («сатир»; never «сатира», which is "satire"). Lore: "Satyrs come from Behind the Door: a country, they say, or a world, and they will not say which. Each says they came through a door and names a different one: a well, a ship's hold, an inn's back stair. None has found their door again. Goat-legged and quick, they live as guests: they play, drink and eat at any table that will have them, and pay in music, never in coin. A gift to one is answered, always, and not always the way the giver wanted. They are cold in the Wend from the first frost on, and say so at every table."
    - Hooks. **S1** (safe now): Rufus once tried to buy a debt owed to a satyr and found no paper to buy. **S2** (Stas's yes): the Wizards' Council makes the laws for magic and has none for a door it has never seen; a Council mage asks every satyr where theirs was. The name **"Behind the Door" / «Из-за двери»** is the handle, built like "the Hollow King" (Stas's yes).
    - Never answered: what or where Behind the Door is; where the doors are and why they don't open again. **Bald Hill is held:** the ring stays cold for a satyr as for anyone; no card, scene or person puts a satyr on a hilltop or by a fire (they revel indoors). Zoya's flag: in Russian «Лысая гора» already means a witches' gathering, so a Russian reader connects the two unprompted; only the DM note holds it.
    - A satyr hero: any origin (7, Embra's loaves, is a good seat); the prologue never says which door. Owed: Mill Scene 1 (the woman at the well says the mill is cursed, looking at the hero).
  - **What the three cost** (Zoya, one flag each): the caves are a place the map does not show; a war-and-hire people arrives before the Free Host has an outline on the compass; Bald Hill is now kept by a note, not by nothing being able to reach it. And by the SRD goblins, hobgoblins and satyrs are all Fey by kind while the hill goblins pay the Hollow King: three hooks point at one answer. It holds only if no line ever says a creature's kind aloud and no people explains another; she proposes both as bible rules (§8 q4). The sheet must not print "Fey" or "Dragon" in words a player reads.
  - Compass outlines, three customs (`hoard_first`, `line_held`, `gift_answered`) and a people record for the kobolds are drafted on her page; they go by PR after Stas's yes.

  **A made people** (Stas, round 6: «и что по кованным у нас?»). What we have: nothing. The warforged are not in SRD 5.2.1; the name and their story belong to a Wizards setting, so Rule 7 keeps out both (and «кованые» is that name's Russian translation). A made person as such is nobody's: the golem, the bronze guard, the tin man are folklore. By our own test it can be built: all nine SRD Constructs are immune to Poison damage and to the Charmed and Poisoned conditions; six have Darkvision; SRD 5.2.1's healing spells mend any creature, so Maren heals one like anyone. The smallest honest cut is the Homunculus's: Medium, Darkvision, no poison harms it, it cannot be Charmed; and the Flesh Golem's Aversion to Fire as its price (Fire damage gives it Disadvantage until the end of its next turn). The larger construct immunities (Exhaustion, Frightened, Paralyzed) are left on the monsters.
  - Its seat is the best one this game has: Saltmouth's custom is `paper_is_law`, and the first thing the clerk must decide is which book a made person goes in, arrivals or cargo. Somewhere a maker holds a paper on the hero. Who made them stays a hook of the same kind as the other three; the Wizards' Council "makes the laws for magic" and is the direction people point.
  - Needs: our own name in both languages (working: "the made" / «деланные»; Zoya's to find); a people or a single maker (hers to seat); a clerk's line (draft, read by Vera: "Made, not born. No poison takes you, and fire frightens you more than it should." / «Тебя не родили, а сделали. Яд тебя не берёт, а огня ты боишься больше, чем стоило бы.»). Not read by Zoya. §8 q7.
- **What the world does with it:** a goblin in Wendford the week a band raids the mill is the hottest seat at the table. The Narrator plays it from the scene text and people's `remembers`, never as a meter (bible: no reputation meter).
- Vera, round 2, could not tell three "small" lines apart, nor "big" from "huge", and asked "which valley?" on an island; the first ten lines above are the redraft.
- **Vera, round 6, on all fourteen lines** (the made people's draft among them): never a passenger; she picked the satyr ("the only line with a homeland in it, and 'a country on no map' is a story I want to be told"), second the made one. But: "Four or five lines would leave me choosing. Fourteen leaves me sorting"; "by line nine I was comparing heights rather than imagining people". The redraft did not cure the blur: halfling against gnome ("both are just 'small'"), dwarf against orc ("both are someone you cannot knock over"), two tall ones, and the goblin read as an orc. So the list owes a third pass in which each line carries a picture and not a size, and the book should not show fourteen at once (§8 q6). At "What are you?" she stopped believing the clerk who never looks up: "he would glance up, if only to check what I am standing on" (§8 q8).
- Russian, the four new lines: the kobold's and the made one's read as natural Russian ("sounds better than the English"); the hobgoblin's «держишь шаг с тем» "sounds translated" (redrafted: «Рослая родня гоблинов; в любом строю идёшь в ногу.»); the satyr's is "a list with no breath in it". The words themselves bring other pictures: «кобольд» a bearded mine spirit out of Hoffmann, «хобгоблин» Puck, «сатир» Pan and wine. Each needs its people's lines to correct the picture, and the rumours did that for her ("I like him better than the Greek one"). The remaining Russian lines are written with her after Stas picks the set.
- In the rumours she smiled at "nobody here has seen a faithful kobold", "We have no mountains, and we say it all the same", "They pay in music, never in coin"; she stopped at kobolds who "dig" while working boats all night (fixed above: they "work for a dragon") and at "law" and "hire" twice in two sentences.

### 4.3 Origins: twelve, three per background

Each origin is one line in the clerk's book, a background in core, and the place where the prologue finds the hero (§5.1). Own words are always open; then the background follows the trade (Fighter or Barbarian: Soldier; Cleric: Acolyte; Wizard: Sage).

| # | Origin (EN) | Background | Why you are at the outer quay |
| --- | --- | --- | --- |
| 1 | "Carried a pike for a lord over the sea." | Soldier | off a ship from a far port, out of quarantine |
| 2 | "Your company was paid off at a barrel last winter. Thirty-three never came to sign. You were alive. You were late." | Soldier | looking for those who did sign |
| 3 | "Guarded the surveyors who set the border stones, and watched the stones vanish by morning." | Soldier | walked in off the flats, by the caravanserai |
| 4 | "Carried salt across the flats at low tide, past the lord's count, until a prison door shut behind you." | Criminal | let out of the Lord's Larder across the strait |
| 5 | "Ran south with a debt behind you, for the country where debts don't follow, and nearly got there." | Criminal | let out of the Lord's Larder |
| 6 | "Knew which night the island's watch drinks, and who paid to know it." | Criminal | over from the caravanserai |
| 7 | "Baked the Hearth Mother's loaves at a shrine up the coast and gave them to whoever came." | Acolyte | off a coaster |
| 8 | "Served a god from over the sea, and came to hear whether it is heard here." | Acolyte | off a ship from a far port |
| 9 | "Washed the drowned the tide brought in, and said the words nobody else on the island knew." | Acolyte | the quarantine yard, across the bay |
| 10 | "Copied maps for a council of mages, and once drew a border you had never seen." | Sage | off a ship from a far port |
| 11 | "Kept the harbourmaster's books, and know what every ship really carried." | Sage | the harbourmaster's tower |
| 12 | "Read every paper aloud for a village that couldn't, until you read one it didn't like." | Sage | over from the caravanserai |

- Criminal, Acolyte and Sage need Alert and Magic Initiate in core (one core PR, M): Stas, round 3, «обязательно».
- Zoya, round 2: 6, 8, 10, 11 and 12 were on the bible as first written (11 with one guard: the Narrator never names a cargo the hero "knows"); 1, 3, 4, 7 and 9 had the wrong shore or a setup nothing pays off and are fixed above; no origin makes the company refuse the hero, and for 2, 4 and 5 a companion objects aloud.
- **Three origins are hot and each owes the board a row** (Zoya): 2, the hero's unsigned share in the lord's treasury, which the four signed away "for those who have not signed below", and Maren knows the face; 4, how the hero left the Larder (released or escaped) is a deed Saltmouth reads; 5, who holds the debt. Stas, round 3: keep them, «чем горячее тем лучше»; Zoya writes the rows with the prologue.
- Vera, round 2: "mostly a feast, because each line is a little story"; the wall was eight proper names in a row ("all said as if I live here"), not the count. The lines above carry the names in plain words; that redraft is not yet re-read by her. Her three: 12, 9, 10.

### 4.4 Vision comes into scope: light and Darkvision

Stas, round 3: «берём зрение в скоуп». Core has no vision today: Darkvision is a line of data on a few stat blocks and on the Dragonborn, nothing reads it, there are no light levels, and Blinded has no effect yet (`docs/PROGRESS.md`). The contract already expects it: a player sees "creatures the viewer perceives (all of them until vision exists)" (protocol §5).

The SRD's words (5.2.1, "Vision and Light" and "Blinded"): Dim Light is Lightly Obscured, "you have Disadvantage on Wisdom (Perception) checks that rely on sight"; Darkness is Heavily Obscured, "You have the Blinded condition when trying to see something there"; Blinded: "Attack rolls against you have Advantage, and your attack rolls have Disadvantage"; Darkvision sees "in Dim Light within a specified range as if it were Bright Light and in Darkness within that range as if it were Dim Light". Two blind sides cancel (one's Disadvantage meets the other's Advantage against), so by the rule darkness only bites when one side sees and the other doesn't, and a single Torch ends it for everyone within its light.

**Decided: the SRD as written** (Stas, round 5; option A of five put to him: A the SRD as written; B the same with a content rule that the party is never left without a light it can keep; C darkness told, not rolled; D a softer rule of our own; E vision left out).

- **Light on a place:** Bright Light, Dim Light or Darkness, said by the scene's header, never by the Narrator; a Torch, a Lamp and a Lantern carry their radius.
- **What it does:** Dim Light is Lightly Obscured; Darkness is Heavily Obscured, and a creature trying to see there is Blinded, with Blinded's attack rules; Darkvision reads Dim as Bright and Darkness as Dim within its range.
- **The Mill does change** (Zoya, round 5; an earlier draft of this section said it did not). Scene 4's stair "goes down into the dark" and its waiting fight is on that stair; nobody in the pack carries a light, and core has no Torch, Lamp or Lantern item at all. The wolves and the goblins have Darkvision. By the rule a human on that stair is Blinded.
- **The SRD already answers it.** Each class's starting equipment holds a light: the Fighter's Dungeoneer's Pack and the Barbarian's Explorer's Pack have 10 Torches, the Cleric's Priest's Pack and the Wizard's Scholar's Pack have a Lamp. The pregens never listed their packs. With the packs in the builds the company owns light by the book, and who holds it is a choice at the table: a Torch takes a hand, and Bren's are full of sword and shield.
- **Owed:** Torch, Lamp, Lantern and Oil in core; the packs' lights in the four builds and the class templates; a light in the header of every scene (Scene 4's stair and Scene 5's cellar first); a place a player can ask about for the cellar's "single lantern".

- **Not in this:** Hide, Stealth and who has noticed whom (still out, as §2 says), Blindsight, Tremorsense beyond the dwarf's Stonecunning, Truesight, magical darkness.
- **Rule 3:** light is public; a creature's Darkvision is on its own sheet, and a foe's is the Narrator's to show, never a number.

## 5. The prologue: from Cork Island to Wendford green

### 5.1 The route (Morrowind's arrival, on our map)

Morrowind starts a stranger off a boat into a census office and lets them walk out into the world; RimWorld lets the start differ by who you are. Ours does both on the map we have: **one start place, the outer quay on Cork Island in Saltmouth Firth, and the origin says in one opening paragraph how the hero came to stand on it** (off a ship, let out of the Lord's Larder across the strait, over from the caravanserai; §4.3). One scene, twelve ways in. From there the road is the one *Fair in Wend* already drives, west to east:

Cork Island (the outer quay, 15 miles down the firth) → lighter up the firth, half a day → **Saltmouth** → lower road, 14 miles → **Midwend**, the Halfway inn → river road, 14 miles → the Millbeck bridge → bridge road, 12 miles → **Wendford** green, market morning: *The Silent Mill*, Scene 1 as written.

Three stops, about 20 minutes each, one hour in all, written as text scenes (0115) through the story factory. In the story it is about three days (Zoya: half a day on the lighter and 14 miles to the Halfway; then 26 miles, in after dark, and the green next morning). **The 40 miles are told, never travelled through the engine**: a `travel` along the bridge road would draw *Fair in Wend*'s `once` bridge card and spend it.

| Stop | Who | Teaches | Ends | The Mill pays it off |
| --- | --- | --- | --- | --- |
| 1. Saltmouth Firth, the outer quay | the hero alone | own words; the first roll, told once in plain words; a small fight alone (Giant Rats in the island's stores: 25 XP each, all of it the hero's) | the hero gets off the island; story XP. A written loss end too: the harbourmaster's men carry the hero out, and stop 2 reads it | the scratching before the rats, heard again at Scene 5's grain chute |
| 2. Saltmouth | the first companion, who stayed in town to find a fourth hand | talking down a fare (never the pay: that is Scene 1's haggle); a companion who heals or covers; the company's own paper, written for the newcomer, read aloud to the last line, and the hero's mark under theirs | the hero's mark stands with the Undersigned's; story XP | the company that signs nothing unread meets, in Scene 1, a reeve who trusts notches over paper |
| 3. The Halfway inn, Midwend, and the road told | the other two, who went ahead | a choice with a price (send word up the valley with a carter, or don't: `word_sent_ahead`); a check that fails and still moves the story; a short rest | Wendford green, market morning; **level 2** and the level-up page; the Mill opens | Osric "waits for you", and now says why |

**The company writes its own paper, for every contract** (Stas, round 3: «отряд сам составляет бумагу - всегда новое правило лора»; round 4: «да, каждого контракта»). New lore: the Undersigned take no work on another's paper. They write it themselves, read it aloud to the last line, and everyone who is party to it marks it: a merchant, a reeve, a newcomer. A company named by a clause it signed unread now lets nobody sign unread. Owed, all Zoya's, by PR: the lore's "The custom" and "Reading and papers" (today "whoever wrote the paper reads it aloud", and the paper is told "in the merchant's voice"); the openings of *Fair in Wend* and *The Way Back*; the four cards in each pack; the Narrator's paper rules; and the Mill's Scene 1, where a reeve who trusts notches over paper is now handed the company's paper. Who holds the pen: Ilsa, or Maren, slowly, when Ilsa has gone ahead; never the hero.

**The sleeve stays bare** (Stas, round 3): the seven crosses are the sheet's; the newcomer gets none.

Zoya's limits, both rounds: the party crosses the Millbeck bridge in one clause and finds it empty (Col and Dunn sit there only after the Mill); stop 2 meets no Brannock, Fenn or Rufus and stays off the fair gate (*Fair in Wend*'s); the Halfway is that quest's night stop and owes one line that remembers the hero; no goblin sign and nothing of the miller's debt before Scene 1; Osric hires on the green.

### 5.2 Companions by the role the hero leaves

The company exists (lore: four of the seven, together since the war). Round 2's first draft sent the one who shares the hero's trade off "after that winter"; Zoya: that breaks the lore twice (the four "have travelled together since", and the seven have no spare place). Her fix, taken: **the one who shares the hero's trade left this autumn, days ago, at Saltmouth.** It gives the company a reason to sign a stranger and a reason to be split: one stayed in town to find a fourth hand, two went ahead to the Halfway. The lore owes one clause ("until this autumn") and who holds the sheet when Ilsa is away (Maren, slowly; never the hero). Stas agreed in round 3. The others are met in order of what a lone hero lacks first:

| The hero's trade | Not in the party | Met at Saltmouth | Met at the Halfway |
| --- | --- | --- | --- |
| Fighter | Bren | Maren (heals) | Torva, Ilsa |
| Barbarian | Torva | Maren | Bren, Ilsa |
| Cleric | Maren | Bren (covers) | Torva, Ilsa |
| Wizard | Ilsa | Maren | Bren, Torva |

One balanced party of four for the Mill, every time, with no new companion to write. Owed (Zoya): the three cards say "Bren's call" and become "the company's call"; the Mill seats the human as `bren` in `adventure.json` and Scene 6 says "Bren, else the first living character": two lines. The Mill's prose names no other companion.

### 5.3 Levels: catching up with the Mill

The Mill's state is level 2: four level 2 characters. So the prologue takes the hero **from 1 to 2**, and the companions are level 2 already (veterans of the war). The Mill stays as it is: no rebalancing. 300 XP: the island's rats give the hero 50 to 100 alone, and each stop's end gives story XP for the rest. Level 3 comes after the Mill: the Mill's own end (story XP) brings the whole party to it, ready for *Fair in Wend*.

## 6. What it takes to build (no rows yet)

| # | Where | What | Size |
| --- | --- | --- | --- |
| E1 | contract + engine (Rule 1) | A quest's or scene's `on_end` awards story XP, written by the engine with the deed (`xp_awarded`, reason `story`) | S |
| E2 | data | Four class templates at level 1 with `recommended` picks for levels 1 to 3 | S |
| E3 | core (Rule 6) | Halfling, Dwarf, Orc, Goliath | M |
| E4 | core | Elf, Gnome, Tiefling with lineage spells | M to L |
| E5 | core | Alert and Magic Initiate (Criminal, Acolyte, Sage work) | M |
| E6 | overlay | The goblin species from SRD pieces | S |
| E11 | core, then contract + engine (Rules 6 and 1) | Vision by the SRD as written (§4.4): light levels on a place; Torch, Lamp, Lantern and Oil; Lightly and Heavily Obscured; Blinded's effect; Darkvision read; a scene's light in its header and in the state; the class packs' lights in the builds | L (2 PRs) |
| E12 | content | A light in every scene's header across the three packs; the Mill's stair and cellar; the cellar lantern's place | M |
| E13 | overlay | The kobold, hobgoblin and satyr species from SRD pieces (Pack Tactics, Sunlight Sensitivity, Magic Resistance as the SRD's stat blocks word them); a creature's kind never printed on the sheet | M |
| E14 | content | The three peoples: a "Strangers in the firth" section of the lore, a people record for the kobolds, three customs, compass outlines (bible, by PR), the safe hooks (K1, K2, H3, S1) and the lines the Mill, the prologue, Ilsa's card and the hills deck owe (§4.2) | M |
| E15 | overlay + content | Only on Stas's yes to §8 q7: a made people from SRD Construct pieces, after Zoya seats and names it | S to M |
| E7 | table (after cutover) | The answers write `characters/<id>/`; the party fills by role; the hero is seated at Scene 1 | M |
| E8 | nat20-app | The arrivals book page, the level-up page, the skip line; a silhouette per trade until portraits | M |
| E9 | content | Three prologue stops as text scenes; the lore clause and the cards' "company's call"; the company's own paper through the lore, three packs' openings and cards; the carriers in Scenes 1 and 5; the rows the hot origins owe | L |
| E10 | content | Only with the goblin: one line in five of the Mill's six scenes (Scene 6's "the goblin" becomes "the prisoner"; in Scene 3 the one who yields begs the hero in Goblin; Gritch opens with "The village hires goblins now") and a pass on the hills deck's 13 goblin mentions | M |

About 15 PRs plus content. Fourteen species where core has two is the largest single part of it; a first build can ship the nine and the goblin and add the three peoples next without changing the design. Yan prices it on Stas's yes.

### 6.1 Exit rows, first cut (decision 0080: each names its lowest layer)

The scope doc owns these; drafted here so nothing is built without a way to check it.

| # | Row | Lowest layer |
| --- | --- | --- |
| 1 | Every trade template builds at level 1 with every species and levels to 3 on `recommended` picks alone | a test with no model (engine) |
| 2 | A quest end with story XP logs `xp_awarded` and opens the level-up when due; the Narrator has no way to set it | a test with no model (contract fixture) |
| 3 | For each of the four trades the party at Scene 1 is four, with the other three trades in it | a test with no model (table) |
| 4 | The three stops play from the outer quay to Wendford green and end at level 2, with no `travel` on the bridge road | a live run smaller than the exit run (`play:scene` on the three stops) |
| 5 | A made hero plays the prologue and the Mill in one sitting; every roll cited; no narration contradicts the hero's species, trade or origin | a full run |
| 6 | A first-timer makes a hero and reaches the green asking nobody anything | a person (Vera on the pages first, then a friend) |
| 7 | In Darkness a creature without Darkvision attacks as Blinded and one with it does not; a lit Torch ends it within its radius | a test with no model (core, then a contract fixture) |

## 7. Checks

### Scope litmus: what Stas would type at the table

| Phrase | Answered? |
| --- | --- |
| «Хочу играть эльфийкой» | Yes, after E4 |
| «А можно за гоблина?» | Yes, after E6 |
| «Пусть её зовут Ната, она возила соль через отмели» | Yes: name, «она», origin 4 or own words |
| «Что я теперь умею?» | Yes: the level-up page and the sheet in words |
| «Давай сразу к мельнице» | Yes: the ready-made Bren |
| «Я вижу в темноте?» (an elf in the cellar, the lantern out) | Yes, after E11 |
| «Я хочу спрятаться за ящиками» (a halfling) | No: Hide is out of scope; Naturally Stealthy is inert |

Six of seven.

### Reference: the "Old Greg's Tavern" screenshots (patterns only)

| Pattern | Keep? | Why |
| --- | --- | --- |
| Name field with three suggestions | Keep | Vera never faces a blank |
| Backstory: own words or one suggested, titled | Keep, as twelve Wend origins | Own words the Narrator uses |
| Quest card: one paragraph, one objective, who to ask | Keep the idea, in our journal's words | |
| HP 15/15, "LVL 1 9/15", AC 11, "1d6", "+2 One-Handed" | Drop | Bare numbers: Vera quits |
| Skills with ±modifiers and progress bars | Drop | Numbers; 5e skills don't grow by use |
| Relationship labels ("Wary", "Smitten") | Drop | A reputation meter; people remember deeds instead |
| Equipment slots | Drop | Our sheet is nat20-app #53's three groups |
| "How did you hear about us?" mid-play | Drop | Breaks the story |

### Vera and Zoya

Round 1 (the signing page, the two-quest outline) and round 2 (the arrivals book with species and origins; the route, companions by role, origins and the goblin), both on 2026-12-10 in this thread's `vera` and `zoya` agents. Their pages are quoted verbatim in the PR. Every finding is folded in where it bites (§4.2, §4.3, §5); what they left open is in §8.

- **Vera, round 2**: "A clerk with a ledger is a person I can picture, and 'pencil until you sign' tells me I can change my mind." Never a passenger. Picks: "Small, and very hard to fool", "I know words that bend the world a little", "Read every paper aloud for a village that couldn't". Stopped at the three "small" species, at "which valley?", at eight proper names in the origins, and at "Bren, the company's sergeant" ("which company?").
- **Zoya, round 2**: the route holds if the bridge is empty and the miles are told; companions by role holds with "this autumn", not "that winter"; five origins on the bible, five fixed, three hot ones owe rows; the board holds a goblin hero ("ours only adds"; "no exceptions" is Stas's) and the Mill owes it a line in five scenes.
- **Zoya, round 6** (the three peoples on Stas's direction): no contradiction with the lore; the Free Host still has no outline on the compass, so H2 waits for it; "three fey or dragon peoples in one evening: is the world still the Wend? Yes, on three conditions: each arrives as one stranger (the hero), not as a crowd; only the kobolds have a place, and it is in the firth, not up the valley; the valley reacts to all three the same way: it stares."
- **Vera, round 6** (fourteen species lines, four in Russian, the three rumours): §4.2. Never a passenger; fourteen is too many at once.
- Not yet re-read by Vera: the redrafted origin lines, and the Russian of everything but the four new species lines.

## 8. Questions for Stas

Answered (rounds 2 and 3): story XP at a quest's end; silhouettes first; all nine SRD species in two core PRs; vision into scope; levels 1 to 2 with level 3 at the Mill's end; the one who shares the hero's trade left this autumn; the company writes its own paper, for every contract; the bare sleeve; the hot origins stay; Alert and Magic Initiate; every new player plays the prologue, and choosing the ready-made hero skips it; the clerk never looks up; Darkness by the SRD as written; the goblin stays as our own species; the kobold, the hobgoblin and the satyr are in as peoples (round 6). Open:

1. **Four hooks that need your yes.** (a) H1: the Mill's goblins take a hobgoblin hero for the Hollow King's collector, and nothing confirms it. (b) K3: a kobold crew bows to Ilsa, or will not work a lighter with her aboard. (c) S2: a Council mage asks every satyr where their door was. (d) H2: a company that marched in step held one of the breaches in the border war, and nobody agrees for whom. Recommended: yes to (a), (b), (c); (d) waits until the Free Host has its outline on the compass.
2. **The satyrs' country is called "Behind the Door" / «Из-за двери»**, named and never explained, like the Hollow King. Take the name? Recommended: yes.
3. **The kobolds sleep in caves under Dancers' Cape, below the lord's gallows, and crew the lighters on the night tides.** It puts your caves on the firth without changing the map, and keeps Zoya's night crews. Take it? Recommended: yes.
4. **Two new rules for the bible** (Zoya; by PR after this is accepted). A1: a people's "where from" is a hook, told in the people's own word or as a direction they point, never a place on the map, never confirmed by the Narrator. A2: a creature's kind in the rules (Fey, Dragon) is never said aloud by anyone in the world. Recommended: yes to both.
5. **The three are stronger than the nine SRD species.** Pack Tactics (kobold, hobgoblin) gives Advantage on most attacks beside a companion; Magic Resistance (satyr) gives Advantage on saves against spells. Take them as the SRD words them, or weaken them, which would be our own rule and not the SRD's? Recommended: as the SRD words them, with Lev reading the Mill's numbers before any row.
6. **Fourteen lines in the clerk's book is too many** (Vera: "fourteen leaves me sorting"). Show five first (human, halfling, dwarf, elf, orc) and one line "Someone rarer" / «Кто-то пореже» that opens the rest? Recommended: yes.
7. **A made people** (your «кованые»). The warforged are not in the SRD and their name is not ours to use; a made person of our own can be built from SRD Construct pieces, and Saltmouth's "paper is law" gives it the best seat in the game (arrivals book or cargo book?). Add it as a fifth species of our own, under our own name, and give it to Zoya? Recommended: yes to the design, built last.
8. **The clerk looks up once.** You kept the clerk who never looks up; Vera stopped believing him exactly at "What are you?". Let that be the one question he looks up for? Recommended: yes.
