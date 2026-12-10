# Your own hero, and the road to the Mill

Status: Proposed, design only. No task rows and no code until Stas accepts it. Decision: 0119 (Proposed). Round 2 (2026-12-10 17:29Z): Stas answered round 1 and widened it (§1); this text replaces round 1's §4 to §9. Round 3 (18:03Z): he answered round 2's eleven questions (§1, §8); three small ones remain.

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

## 2. What this changes in scope (said plainly)

| Rule today | Where | After this design |
| --- | --- | --- |
| Character creation is out | `CLAUDE.md` Scope, demo scope §5, living-world scope §4 | **In**, for the human's hero |
| Level-up is out | demo scope §5 | 2 → 3 is in since Milestone 9 (decision 0060). This adds **1 → 2** |
| Long rests are out | demo scope §5 | In since Milestone 9. Nothing new |
| Vision and darkvision are out | demo scope §5, living-world scope §4 | **In** (Stas, round 3): light and Darkvision, the narrow cut of §4.4 |
| Hide and Stealth are out | demo scope §5, living-world scope §4 | **Still out.** The halfling's Naturally Stealthy and the Hide half of the goblin's Nimble Escape are written on the sheet in words and do nothing |
| "SRD is the world, no exceptions" (bible, Stas 2026-11-06) | storytelling bible, Why | The goblin is the one exception asked for: built only from SRD pieces (§4.2) |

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

### 4.2 Species: the nine of SRD 5.2.1, and the goblin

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

- **Which nine, and why nine** (Stas, round 3): SRD 5.2.1's "Character Species" chapter lists exactly these: Dragonborn, Dwarf, Elf, Gnome, Goliath, Halfling, Human, Orc, Tiefling. The 2024 Player's Handbook has a tenth, the Aasimar; it is not in the SRD, so Rule 7 keeps it out.
- **All ten, in two core PRs:** the S tier first (Halfling, Dwarf, Orc, Goliath, Goblin), the spell lineages second (Elf, Gnome, Tiefling). Lineage spells need their cantrips in core; the second PR is the larger.
- **The goblin is not an SRD 5.2.1 player species** (Stas asked in round 3). The SRD has goblins only as monsters: Goblin Minion, Goblin Warrior, Goblin Boss. A playable goblin exists in a Wizards book outside the SRD, and Rule 7 forbids its text. So ours is built only from SRD pieces, and the rules stay SRD: Small, Darkvision 60 ft, and **Nimble Escape** as the SRD 5.2.1 Goblin Warrior has it (Disengage or Hide as a Bonus Action; Hide does nothing while Stealth is out). Our own text, CC-BY-4.0, in our overlay, not core's registry (Rule 6: adventure-only content). It is an addition the SRD does not make ("ours only adds", the bible's guardrail 2), the one of its kind: kept in the design on Stas's round 2 word, confirmed or struck in §8 q1.
- **Others we could build the same way** (Stas, round 4). The test for a species of our own: every trait is on an SRD 5.2.1 stat block; none needs a rule that is out of scope; the Wend has, or can be given, a people behind it; and it gives a seat the nine don't. Against the SRD's 330 stat blocks:

  | Candidate | SRD pieces | Verdict |
  | --- | --- | --- |
  | **Kobold** | Small, Darkvision, Pack Tactics, Sunlight Sensitivity (Kobold Warrior) | **Worth adding, second after the goblin.** The one species that plays the light: daylight is against it, the dark and a friend at its shoulder are for it. Needs vision (§4.4) and a home on the board (none today: Zoya's) |
  | **Hobgoblin** | Medium, Darkvision, Pack Tactics (Hobgoblin Warrior) | Possible, later. A hill band's soldier; shares the goblin's cost in the Mill. Pack Tactics with no drawback is stronger than any SRD species' trait, so it waits for a reason in the story |
  | Bugbear | Abduct, Grab | No: built on grappling, which is out |
  | Merfolk | Speed 10 ft. on land, Amphibious | No: can't walk the road |
  | Centaur, Minotaur | Large | No: Large heroes break the maps and the party |
  | Satyr | Magic Resistance, Speed 40 | No for now: stronger than the nine, and no people on the board |
  | Gnoll | a Fiend in the SRD; Rampage | No: the SRD makes it a fiend, not a people |
  | Grimlock | Blindsight | No: outside vision's cut |
  | Aasimar and other book species | not in the SRD | No: Rule 7 |

  In the Wend a seat is made more by a people than by a species: customs are per people (the valley, the Corrins, the Free Host, the hill bands, Saltmouth, the far ports), and the twelve origins already seat a human among any of them. A new species earns its place only when a people stands behind it. Neither the kobold nor the hobgoblin has been read against the board by Zoya yet.
- **What the world does with it:** a goblin in Wendford the week a band raids the mill is the hottest seat at the table. The Narrator plays it from the scene text and people's `remembers`, never as a meter (bible: no reputation meter).
- Vera, round 2, could not tell three "small" lines apart, nor "big" from "huge", and asked "which valley?" on an island: the lines above are the redraft, not yet re-read by her. Her pick: "Small, and very hard to fool." Russian lines are written with her after Stas picks the set.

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

Common to every option: a place's light (Bright, Dim, Darkness) is said by the scene's header, never by the Narrator, and a Torch or a Lantern carries its radius. What Darkness then does is open: Stas did not like "fights as Blinded" (round 4). The options:

| | Option | What the player meets | Cost and catch |
| --- | --- | --- | --- |
| A | The SRD as written | In the dark without light or Darkvision: your blows at Disadvantage, blows at you at Advantage, sight checks fail | Core: Blinded's effect, light levels, Darkvision. Honest to "SRD is the world" |
| **B** | **The SRD as written, and the content never leaves the party without a light it can keep** (recommended) | The same rule, met only when the light is lost: the company carries a lantern (Maren's), every dark place has something to light, and "the lantern goes out" is an event the scene writes, with a way to relight it. The fight is over the lantern, not against a penalty | A's core work plus one content rule for scenes. Darkvision is an edge, not a requirement |
| C | Darkness is what you are told, not what you roll | The Narrator tells a hero with light or Darkvision what the dark holds and tells the others less; no Blinded | No core work. A house rule by omission: the story says "pitch dark" while the dice fall as at noon |
| D | A softer rule of our own | Darkness counts as Dim for everyone (Disadvantage on sight Perception only); Darkvision removes it | Small core work. Not the SRD: the first rule of ours that overrides one of its |
| E | Leave vision out after all | Darkvision stays a word on the sheet | Nothing. Round 2's recommendation |

- **Not in any of these:** Hide, Stealth and who has noticed whom (still out, as §2 says), Blindsight, Tremorsense beyond the dwarf's Stonecunning, Truesight, magical darkness.
- **The Mill does not change:** its scenes are daylight, a storeroom "dim and white with dust" and a cellar "lit by a single lantern"; each gets its light written down, and the goblins' Darkvision finally means something if the lantern goes out.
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
| E11 | core, then contract + engine (Rules 6 and 1) | Vision, by the option Stas picks in §4.4. For A or B: light levels on a place, Torch and Lantern, Lightly and Heavily Obscured, Blinded's effect, Darkvision read; a scene's light in its header and in the state | L (2 PRs) for A or B |
| E7 | table (after cutover) | The answers write `characters/<id>/`; the party fills by role; the hero is seated at Scene 1 | M |
| E8 | nat20-app | The arrivals book page, the level-up page, the skip line; a silhouette per trade until portraits | M |
| E9 | content | Three prologue stops as text scenes; the lore clause and the cards' "company's call"; the company's own paper through the lore, three packs' openings and cards; the carriers in Scenes 1 and 5; the rows the hot origins owe | L |
| E10 | content | Only with the goblin: one line in five of the Mill's six scenes (Scene 6's "the goblin" becomes "the prisoner"; in Scene 3 the one who yields begs the hero in Goblin; Gritch opens with "The village hires goblins now") and a pass on the hills deck's 13 goblin mentions | M |

About 12 PRs plus content. Yan prices it on Stas's yes.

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
| 7 | (options A and B) In Darkness a creature without Darkvision attacks as Blinded and one with it does not; a lit Torch ends it within its radius | a test with no model (core, then a contract fixture) |

## 7. Checks

### Scope litmus: what Stas would type at the table

| Phrase | Answered? |
| --- | --- |
| «Хочу играть эльфийкой» | Yes, after E4 |
| «А можно за гоблина?» | Yes, after E6 and Stas's §8 q2 |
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
- Not yet re-read by Vera: the redrafted species and origin lines, and every Russian line.

## 8. Questions for Stas

Answered (rounds 2 and 3): story XP at a quest's end; silhouettes first; all nine SRD species in two core PRs; vision into scope; levels 1 to 2 with level 3 at the Mill's end; the one who shares the hero's trade left this autumn; the company writes its own paper, for every contract; the bare sleeve; the hot origins stay; Alert and Magic Initiate; every new player plays the prologue, and choosing the ready-made hero skips it; the clerk never looks up. Open:

1. **Darkness.** Which of §4.4's five: A, the SRD as written; B, the SRD as written with content that never leaves the party without a light it can keep (recommended); C, darkness as what you are told, with no rule; D, a softer rule of our own; E, vision stays out? And what was it in "fights as Blinded" that you disliked: the hero made helpless, or the rule itself?
2. **The goblin, knowing it is not in the SRD.** A species of our own from SRD pieces, with a line owed in five Mill scenes and a pass on the hills deck. Keep it? Recommended: yes.
3. **More species of our own.** Add the kobold as the second (it plays the light, and needs option A or B and a home on the board from Zoya), and hold the hobgoblin for a story that needs it? Recommended: yes to both; nothing else in the SRD passes the test of §4.2.
