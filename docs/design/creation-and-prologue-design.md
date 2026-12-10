# Your own hero, and the road to the Mill

Status: Proposed, design only. No task rows and no code until Stas accepts it. Decision: 0119 (Proposed). Round 2 (2026-12-10 17:29Z): Stas answered round 1 and widened it (§1); this text replaces round 1's §4 to §9.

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

## 2. What this changes in scope (said plainly)

| Rule today | Where | After this design |
| --- | --- | --- |
| Character creation is out | `CLAUDE.md` Scope, demo scope §5, living-world scope §4 | **In**, for the human's hero |
| Level-up is out | demo scope §5 | 2 → 3 is in since Milestone 9 (decision 0060). This adds **1 → 2** |
| Long rests are out | demo scope §5 | In since Milestone 9. Nothing new |
| Vision and darkvision, Hide and Stealth are out | demo scope §5, living-world scope §4 | **Still out.** A species' Darkvision or Naturally Stealthy is written on the sheet in words and does nothing, as today (§4.2) |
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

| Species | The line (EN) | In the Wend | Fork work | Inert while out of scope |
| --- | --- | --- | --- | --- |
| Human | "Like most people anywhere." | most of the valley | done | none |
| Dragonborn | "Scaled, with a dragon's breath in your chest." | Ilsa | done | Darkvision |
| Halfling | "Small, light on your feet, and luck tends to like you." | the Corrins, the road folk | S: Brave, Luck, Nimbleness | Naturally Stealthy |
| Dwarf | "Short, broad, and hard to put down." | from over the sea | S: Dwarven Toughness, poison resistance | Darkvision; Stonecunning |
| Orc | "Big, and you get back up when others stay down." | from over the sea | S: Adrenaline Rush, Relentless Endurance | Darkvision |
| Goliath | "Head and shoulders above everyone, with a giant somewhere in the family." | from over the sea | S to M: one giant ancestry, Powerful Build | none |
| Elf | "You live long, sleep lightly and see in the dark." | from over the sea | M: lineage spells, Fey Ancestry, Keen Senses, Trance | Darkvision |
| Gnome | "Small, and very hard to fool." | from over the sea | M: Gnomish Cunning, lineage spells | Darkvision |
| Tiefling | "Horned, with something old and not quite human in your blood." | from over the sea | M: legacy spells, resistance | Darkvision |
| **Goblin** (ours) | "Green-skinned, sharp-toothed, and people look at you twice." | the hills; a goblin hero comes by origins 4 to 6 only | S: our overlay species `nat20_demo::species.goblin` | Darkvision |

- **Recommended:** all ten, in two core PRs: the S tier first (Halfling, Dwarf, Orc, Goliath, Goblin), the spell lineages second (Elf, Gnome, Tiefling). Lineage spells need their cantrips in core; the second PR is the larger.
- **The goblin is not an SRD 5.2.1 player species.** Built only from SRD pieces so the rules stay SRD: Small, Darkvision 60 ft, and **Nimble Escape** as the SRD 5.2.1 Goblin Warrior has it (Disengage or Hide as a Bonus Action; Hide does nothing while Stealth is out). Our own text, CC-BY-4.0, in our overlay, not core's registry (Rule 6: adventure-only content). It breaks "SRD is the world, no exceptions" for player species only: Stas's call (§8 q2).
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

- Criminal, Acolyte and Sage need Alert and Magic Initiate in core (one core PR, M). Until then the trade picks the background and the origin is words only.
- Zoya, round 2: 6, 8, 10, 11 and 12 were on the bible as first written (11 with one guard: the Narrator never names a cargo the hero "knows"); 1, 3, 4, 7 and 9 had the wrong shore or a setup nothing pays off and are fixed above; no origin makes the company refuse the hero, and for 2, 4 and 5 a companion objects aloud.
- **Three origins are hot and each owes the board a row** (Zoya): 2, the hero's unsigned share in the lord's treasury, which the four signed away "for those who have not signed below", and Maren knows the face; 4, how the hero left the Larder (released or escaped) is a deed Saltmouth reads; 5, who holds the debt. Keep them, with the rows written alongside, or cool them: §8 q8.
- Vera, round 2: "mostly a feast, because each line is a little story"; the wall was eight proper names in a row ("all said as if I live here"), not the count. The lines above carry the names in plain words; that redraft is not yet re-read by her. Her three: 12, 9, 10.

## 5. The prologue: from Cork Island to Wendford green

### 5.1 The route (Morrowind's arrival, on our map)

Morrowind starts a stranger off a boat into a census office and lets them walk out into the world; RimWorld lets the start differ by who you are. Ours does both on the map we have: **one start place, the outer quay on Cork Island in Saltmouth Firth, and the origin says in one opening paragraph how the hero came to stand on it** (off a ship, let out of the Lord's Larder across the strait, over from the caravanserai; §4.3). One scene, twelve ways in. From there the road is the one *Fair in Wend* already drives, west to east:

Cork Island (the outer quay, 15 miles down the firth) → lighter up the firth, half a day → **Saltmouth** → lower road, 14 miles → **Midwend**, the Halfway inn → river road, 14 miles → the Millbeck bridge → bridge road, 12 miles → **Wendford** green, market morning: *The Silent Mill*, Scene 1 as written.

Three stops, about 20 minutes each, one hour in all, written as text scenes (0115) through the story factory. In the story it is about three days (Zoya: half a day on the lighter and 14 miles to the Halfway; then 26 miles, in after dark, and the green next morning). **The 40 miles are told, never travelled through the engine**: a `travel` along the bridge road would draw *Fair in Wend*'s `once` bridge card and spend it.

| Stop | Who | Teaches | Ends | The Mill pays it off |
| --- | --- | --- | --- | --- |
| 1. Saltmouth Firth, the outer quay | the hero alone | own words; the first roll, told once in plain words; a small fight alone (Giant Rats in the island's stores: 25 XP each, all of it the hero's) | the hero gets off the island; story XP. A written loss end too: the harbourmaster's men carry the hero out, and stop 2 reads it | the scratching before the rats, heard again at Scene 5's grain chute |
| 2. Saltmouth | the first companion, who stayed in town to find a fourth hand | talking down a fare (never the pay: that is Scene 1's haggle); a companion who heals or covers; a guard job's paper read aloud to the last line, and the hero's mark under theirs | the hero's mark stands with the Undersigned's; story XP | the company that signs nothing unread meets, in Scene 1, a reeve who trusts notches over paper |
| 3. The Halfway inn, Midwend, and the road told | the other two, who went ahead | a choice with a price (send word up the valley with a carter, or don't: `word_sent_ahead`); a check that fails and still moves the story; a short rest | Wendford green, market morning; **level 2** and the level-up page; the Mill opens | Osric "waits for you", and now says why |

Zoya's limits, both rounds: the party crosses the Millbeck bridge in one clause and finds it empty (Col and Dunn sit there only after the Mill); stop 2 meets no Brannock, Fenn or Rufus and stays off the fair gate (*Fair in Wend*'s); the Halfway is that quest's night stop and owes one line that remembers the hero; no goblin sign and nothing of the miller's debt before Scene 1; Osric hires on the green.

### 5.2 Companions by the role the hero leaves

The company exists (lore: four of the seven, together since the war). Round 2's first draft sent the one who shares the hero's trade off "after that winter"; Zoya: that breaks the lore twice (the four "have travelled together since", and the seven have no spare place). Her fix, taken: **the one who shares the hero's trade left this autumn, days ago, at Saltmouth.** It gives the company a reason to sign a stranger and a reason to be split: one stayed in town to find a fourth hand, two went ahead to the Halfway. The lore owes one clause ("until this autumn") and who holds the sheet when Ilsa is away (Maren, slowly; never the hero): Stas's call, §8 q5. The others are met in order of what a lone hero lacks first:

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
| E7 | table (after cutover) | The answers write `characters/<id>/`; the party fills by role; the hero is seated at Scene 1 | M |
| E8 | nat20-app | The arrivals book page, the level-up page, the skip line; a silhouette per trade until portraits | M |
| E9 | content | Three prologue stops as text scenes; the lore clause and the cards' "company's call"; the carriers in Scenes 1 and 5; the rows the hot origins owe | L |
| E10 | content | Only with the goblin: one line in five of the Mill's six scenes (Scene 6's "the goblin" becomes "the prisoner"; in Scene 3 the one who yields begs the hero in Goblin; Gritch opens with "The village hires goblins now") and a pass on the hills deck's 13 goblin mentions | M |

About 10 PRs plus content. Yan prices it on Stas's yes.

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

## 7. Checks

### Scope litmus: what Stas would type at the table

| Phrase | Answered? |
| --- | --- |
| «Хочу играть эльфийкой» | Yes, after E4 |
| «А можно за гоблина?» | Yes, after E6 and Stas's §8 q2 |
| «Пусть её зовут Ната, она возила соль через отмели» | Yes: name, «она», origin 4 or own words |
| «Что я теперь умею?» | Yes: the level-up page and the sheet in words |
| «Давай сразу к мельнице» | Yes: the ready-made Bren |
| «Я хочу спрятаться за ящиками» (a halfling) | No: Hide is out of scope; Naturally Stealthy is inert |

Five of six.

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

Answered in round 2: story XP at a quest's end (yes); silhouettes now, portraits later (yes); design only for now. Open:

1. **The species set.** All nine SRD species plus the goblin, in two core PRs (Halfling, Dwarf, Orc, Goliath first; Elf, Gnome, Tiefling with their lineage spells second), or a smaller set to start? Recommended: all, in that order.
2. **The goblin.** It is not an SRD 5.2.1 player species. Allow it as the one exception to "SRD is the world", built only from SRD pieces (Small, Darkvision, the Goblin Warrior's Nimble Escape), at the price of one line in five Mill scenes and a pass on the hills deck? Recommended: yes, and it ships with the prologue's content, not before.
3. **Darkvision and Naturally Stealthy.** Six species see in the dark and the halfling hides behind bigger folk; vision and Stealth are out of scope. Write them on the sheet in words with no effect (recommended), or bring vision into scope with this milestone?
4. **Levels.** The Mill's state is level 2. The prologue takes the hero from 1 to 2, the companions are level 2 veterans from the start, and the Mill's own end brings everyone to level 3 by story XP. Agree? Recommended: yes; the Mill needs no rebalancing.
5. **Who isn't there.** The companion who shares the hero's trade left the company this autumn at Saltmouth, so the party is always a balanced four. This adds "until this autumn" to the lore's "the four have travelled together since". Agree, or keep all four and seat a party of five (the Mill is budgeted for four)? Recommended: agree.
6. **The paper the hero signs.** The lore gives the company a custom about other people's papers and no paper of its own. A Saltmouth guard job's paper, read aloud, with the hero's mark under theirs (Zoya, recommended), or new lore: the company writes its own paper for a stranger?
7. **The newcomer's sleeve.** The seven crosses are the seven marks on the sheet. Does the newcomer's sleeve stay bare (recommended: the crosses are the sheet's, and a bare sleeve is a question strangers ask), or does the company stitch an eighth?
8. **The hot origins.** Keep origin 2 (one of the thirty-three, with a share still in the lord's treasury), 4 (out of the Lord's Larder) and 5 (a debt behind you), each with the board row it owes, or cool them to plain pasts? Recommended: keep all three; Zoya writes the rows with the prologue.
9. **Backgrounds in core.** The twelve origins need Criminal, Acolyte and Sage to work: Alert and Magic Initiate in core, one PR. Agree? Recommended: yes.
10. **Every new player?** Is the prologue how every new player starts, with the ready-made Bren as the skip, or an option beside the Mill? Recommended: every new player.
11. **The clerk's order.** Vera noticed the clerk asks "What are you?" without looking up and "What do people see?" last. Keep the clerk who never looks up (recommended: it is a character), or put the look first?
