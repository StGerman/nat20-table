# Your own hero, and the road to the Mill

Status: Proposed, design only. No task rows and no code until Stas accepts it. Decision: 0119 (Proposed). Scope: a new scope doc follows only if Stas says yes to §9 q1.

## 1. What Stas asked (thread, 2026-12-10)

«А давай подумаем над созданием персонажа и онбордингом-обучением, что-то типа кампейна до мельницы, где мы прокачаем героя до третьего уровня.»

Three linked things: the player makes their own hero; the first hour teaches the game without a tutorial screen; a short run of quests before *The Silent Mill* takes the hero from level 1 to level 3.

## 2. What this changes in scope (said plainly)

| Rule today | Where | After this design |
| --- | --- | --- |
| Character creation is out | `CLAUDE.md` Scope, demo scope §5, living-world scope §4 ("still out") | **In**, for the human's hero only, inside what core has (§4) |
| Level-up is out | demo scope §5 | Already in since Milestone 9 for 2 → 3 (living-world scope §4, decision 0060). This design adds **1 → 2** |
| Long rests are out | demo scope §5 | Already in since Milestone 9. Nothing new |
| Party of four level 2 pregens | demo scope §3 | The Mill is played at **level 3** after the prologue, or at level 2 from a pregen as today (§7) |

The demo scope is frozen and stays so. A new scope doc (`docs/scope/your-own-hero-scope.md`) needs Stas's agreement before rows; `CLAUDE.md`'s Scope section gets one line pointing to it, as Milestones 9 and 11 did.

## 3. What exists (main 61274d8, core pin a17ac1f)

The engine is further along than the scope text says.

- **XP and level-up run end to end** (protocol §4.14, Milestone 9): fights award SRD XP, `level_up` / `answer_level_up` walk core's prompts, each with a `recommended` pick from the pregen file; a prompt with one answer answers itself. The roster saves level, XP and picks between sessions (§4.15).
- **Level 3 is built for all four classes** (CHR-12): Champion, Berserker, Life Domain, Evoker. Each class has **one** subclass in core, so level 3 asks the player nothing about it: the engine picks it.
- **Level 1 builds**: the pregen loader already builds a character from level 1 up through core. A level 1 build file is data.
- **What core has to make a hero from:** classes Fighter, Cleric, Wizard, Barbarian (Warlock is a test stub); species Human and Dragonborn only; backgrounds Acolyte, Criminal, Sage, Soldier, but **only Soldier works**: the other three carry a placeholder origin feat (Alert and Magic Initiate are not in core). All four pregens are Soldiers today.
- **XP is only for fights.** SRD 5.2.1 says XP is "awarded by the Game Master" for overcoming challenges and completing adventures, but the engine has no award outside a fight.
- **Where a hero would live:** decision 0116 already lays the base for "a character editor will come": `characters/<id>/` = `build.json` + `character.md` + `face.jpg`, and who sits is the table's choice, not the pack's. How a stranger joins the Undersigned was left for this moment (0116 q8).
- **The freeze** (decision 0118): `table/` and `agents/` are frozen from B7 until the Rust cutover (about late January). Any table-side code of this design lands in Rust, after cutover.

### The arithmetic that shapes the prologue

SRD 5.2.1: level 2 at 300 XP, level 3 at 900 XP, per character. A Goblin Warrior is 50 XP, split across the party. Four characters at level 3 need 3,600 XP between them: about 72 goblins. Fights alone can't do it in an hour. **Story XP is required**: the quest's end awards it, through the engine (§6, E1).

## 4. Making the hero: five questions on the company's paper

The game is called Fine Print and the company is the Undersigned. Making a hero is **signing on**: the company exists (Bren, Maren, Ilsa, Torva and three others since the war, `lore/the_wend_valley.md`), three of the seven have left, and it is short of hands. The page is the paper the company writes for a stranger, which Maren reads aloud by the company's custom before the hero signs (Zoya: the lore has no book; Ilsa copies the name into her accounts later). It is drawn in the title-page layout Stas picked for sign-in (T2, quill, button at the foot). Each blank is one question in «ты», with a recommended answer already pencilled in, two or three others, and room for own words. Everything a first-timer can't judge (ability scores, skills, spells, gear) comes from the chosen line's template, and the sheet shows it afterwards in words.

| # | The question (EN / RU) | Picks | What it writes |
| --- | --- | --- | --- |
| 1 | "What name do you sign with?" / «Каким именем ты подпишешься?» | own words, or 3 Wend names (short, per the naming rule) | `character.md` header `names` |
| 2 | "How should the story speak of you?" / «Как о тебе рассказывать?» | he / she / they · «он» / «она» | pronouns (Russian verbs need them) |
| 3 | "What will you do for the company?" / «Что ты будешь делать в отряде?» | 4 lines, one per class, no class word on the face | `build.json` from the class template |
| 4 | "What did you do before?" / «Чем ты жил раньше?» or «жила», from question 2 | own words, or one suggested line per class | `character.md` body; the Narrator reads it |
| 5 | "What do people see when they look at you?" / «Что видят люди, когда смотрят на тебя?» | own words, or skip | `look` |

The four lines for question 3 (draft; Vera reads them, §8):

- "I stand in front and hold the line." («Я встаю впереди и держу удар.») → Fighter
- "I keep the others alive, and keep faith." («Я не даю своим умереть и держусь веры.») → Cleric
- "I know words that bend the world a little." («Я знаю слова, которые чуть-чуть гнут мир.») → Wizard
- "When the fight starts, nobody holds me back." («Когда начинается драка, меня не удержать.») → Barbarian (Zoya: the first draft pencilled in a feeling; Vera read the English "it" as a confession)

**Not asked, on purpose:** ability scores (the SRD standard array, placed by the template), species (Human, the only one with no rules outside scope; Dragonborn is a §9 question), background (Soldier for all until core has Alert and Magic Initiate: the player's own words in question 4 carry the past, the mechanics stay honest), skills, spells, gear, coin.

The pencilled past for the Fighter line (Zoya's fix, lore: the valley has never seen the lord's court): "Carried a pike for a lord the valley has never seen." / «Носил пику за лорда, которого в долине никто не видел.» (or «Носила», from question 2: Vera caught a pencilled woman's name next to a masculine past).

**Skip it all:** one line under the page seats today's pregen and skips the beginning. The draft "Sign as Bren" failed Vera (who is Bren, what is the Mill, «за Брена» reads as forging his signature). Redraft: "Play a ready-made hero instead: Bren, the company's sergeant" / «Играть готовым героем: Брен, сержант отряда».

## 5. The prologue: two quests, one level each

Taught by doing, never by a tutorial screen: each scene teaches one thing, and a companion is the teacher. The hero is a **newcomer** to a company that already exists (Zoya: the lore, the four cards, the compass and 47 deck notes all assume it; a company formed around the hero rewrites them all). Two quests, about 25 minutes each, written as text scenes (0115) through the story factory (Zoya writes, Vera paper-plays, then a Narrator run).

| Quest | Where | Teaches | Who | Ends | Plants for the Mill |
| --- | --- | --- | --- | --- | --- |
| 1. The paper (≈25 min) | Saltmouth: a grain store the harbour has stopped paying for | own words; the first roll, told once in plain words; a small fight (Giant Rats) next to someone who heals | Maren reads the paper; Torva in the fight | the hero signs; **level 2** | what scratching in stored grain sounds like: in Scene 5 at the grain chute a companion who was there names it (carrier owed in s5). Must not steal the chute's surprise |
| 2. The road up the valley (≈25 min) | the 40 miles from Saltmouth to Wendford, a job of its own on the way, one night out | a choice with a price; a check that fails and still moves the story; a short rest; reading the sheet | Ilsa copies the name into her accounts at the fire | the green at Wendford on a market morning, the wheel heard, not seen; **level 3**; the Mill's Scene 1 opens as written | someone who saw the party on the road carries word to Wendford, so Osric "waits for you" for a reason (a Scene 1 variant owed). Must not steal the silent wheel, the snare or the goblin tracks |

Zoya's board limits: Q2 stays off the Millbeck bridge (Col and Dunn's toll is *Fair in Wend*'s); no goblin sign and nothing of the miller's debt before Scene 1 (a valley rumour of bands moving west is fine); Osric hires them on the green, so Q2's reason to travel is its own job. **Owed:** where Bren is while the hero holds the fourth seat (§9 q10), and Scene 1 standing the hero in Bren's place (characters-design §6.3).

Level-up is a page of its own between quests, not a menu mid-scene: one sentence of what the hero has learned, never "you are stronger" (Vera: "One evening of work and I'm stronger? I'd believe 'you know how'"), with how often it is said in words ("once, until you next rest", not a bare "once"), one plain choice when core has one (a Wizard's spells, a Cleric's prayers), the recommended one pencilled in. Level 3 adds one paragraph naming the new gift (for a Fighter, Champion's "your blows find the gap more often"), with no choice, because core has one subclass per class.

## 6. What it takes to build (no rows yet)

| # | Where | What | Size |
| --- | --- | --- | --- |
| E1 | contract + engine (Rule 1) | A quest's or scene's `on_end` can award story XP, written by the engine with the deed (`xp_awarded`, reason `story`); the Narrator never sets it | S |
| E2 | data | Four class templates at level 1 (`characters/templates/<class>/build.json`) with `recommended` picks for levels 1 to 3 | S |
| E3 | core (Rule 6) | Only if §9 q4 says yes: Alert and Magic Initiate, so Criminal, Acolyte and Sage work | M |
| E4 | table (after the Rust cutover) | The five answers write `characters/<id>/`; companions are built at the hero's level from their own build files | M |
| E5 | nat20-app | The signing page, the level-up page, the skip line | M |
| E6 | content | Two prologue quests as text scenes; the Mill's fights restood for level 3 in the scene text (§7) | L |

Roughly 6 PRs plus content, most of it after the Rust cutover. Yan prices it once Stas says yes.

## 7. The Mill at level 3

The Mill was budgeted for four level 2 characters (demo scope §3). At level 3 the same fights fall from Moderate to Low. Recommended: the scene text stands one more goblin in each fight when the party is level 3 (0115: the Narrator stands what the text says), and the Mill stays as it is for a level 2 pregen party. The other way, ending the prologue at level 2 and reaching 3 in the Mill, keeps the Mill untouched but breaks the "to level 3" Stas asked for.

## 8. Checks

### Scope litmus: what Stas would type at the table

| Phrase | Answered? |
| --- | --- |
| «Хочу играть эльфийкой» | No. Core has Human and Dragonborn only; the Elf needs darkvision, which is out of scope. The hero is human; this is §9 q3 |
| «Пусть её зовут Ната, она бывшая контрабандистка» | Yes: name, «она», own words for the past, read by the Narrator |
| «Что я теперь умею?» (after a level) | Yes: the level-up page and the sheet in words |
| «Лечить или бить?» (Cleric at level 2) | Yes: one plain choice, the recommended pencilled in |
| «Давай сразу к мельнице» | Yes: the ready-made Bren, or a made hero brought to level 3 with recommended picks (SRD "Starting at Higher Levels") |

Four of five: build it.

### Reference: the "Old Greg's Tavern" screenshots (patterns only)

| Pattern | Keep? | Why |
| --- | --- | --- |
| Name field with three suggestions, one picked | Keep | Vera never faces a blank |
| Backstory: own words, or one suggested story with a title | Keep, with the suggestion rooted in Wend | Own words that the Narrator then uses |
| Quest card: one paragraph, one objective, who to ask | Keep the idea, in our journal's words | Tells a returning player where they are |
| Move shown with "Success" beside it | Already ours (the told line) | |
| HP 15/15, "LVL 1 9/15" XP bar, AC 11, "1d6", "+2 One-Handed" | Drop | Bare numbers: Vera quits; our sheet speaks in words |
| Skill list with ±modifiers and progress bars | Drop | Numbers again; skills don't grow by use in 5e |
| Relationship labels ("Wary", "Smitten") | Drop | A reputation meter; the bible says no meter, people remember deeds (`remembers`) |
| Equipment slots (head, chest, rings) | Drop | Not our sheet (nat20-app #53's three groups) |
| "How did you hear about us?" in the middle of play | Drop | Breaks the story; no survey at the table |

### Vera and Zoya

Both read on 2026-12-10, in this cloud thread's `vera` and `zoya` agents; their pages are quoted verbatim in the PR. Folded in above:

- **Vera** (the signing page and a level-up page, EN and RU) was a passenger nowhere on the first page and picked "I keep the others alive" ("I've kept dogs alive for fifty years"). She failed "Sign as Bren", the bare "once", "You are stronger than you were this morning", the English "When it starts", and a pencilled woman's name next to «Носил». Each is fixed in §4 and §5.
- **Zoya**: newcomer, not a company forming around the hero; Bren's whereabouts owed; Saltmouth to Wendford is 40 miles and Scene 1 opens on the green with the wheel heard; the bridge is *Fair in Wend*'s; the lore has no book (Maren reads the paper aloud, Ilsa copies the name); the pencilled past and the Barbarian line were off the bible and are fixed; the other three class lines are on it. One setup per quest that the Mill pays off, with the carriers owed (§5).

## 9. Questions for Stas

1. **Scope.** Bring character creation (human's hero only) and level 1 → 2 into scope, through a new scope doc, with the demo scope left frozen? Recommended: yes.
2. **Where the prologue sits.** Is the prologue the way every new player starts, with the ready-made Bren as the skip, or an option offered next to the Mill? Recommended: every new player starts there; returning players and the skip go straight to the Mill.
3. **Species.** Human only, or Human and Dragonborn (both in core)? Elf, Dwarf, Halfling need fork work and touch vision and stealth, which are out. Recommended: Human only for now; the look in own words carries the rest.
4. **Background.** Soldier for everyone with the past in own words (honest, no fork work), or add Alert and Magic Initiate to core so Criminal, Acolyte and Sage work? Recommended: Soldier now, the three later in their own core PR.
5. **Story XP.** Quest ends award XP through the engine, written in the quest header (SRD: "awarded by the Game Master" for completing adventures). Agree? Recommended: yes; the alternative is about 70 goblins.
6. **Companions' level.** The companions join at the hero's level and grow with them, or stay level 2 pregens as today? Recommended: they grow with the hero, from their own build files.
7. **The Mill at level 3.** One more foe per fight in the scene text for a level 3 party (recommended), or end the prologue at level 2?
8. **The face.** A made hero has no portrait until image generation runs at the table (after Sign in with ChatGPT). Until then: the bare chapter ornament, or a drawn silhouette in the portrait style? Recommended: the silhouette, one drawing per class line.
9. **When.** The table side lands only after the Rust cutover (0118 freeze). Start now with what isn't frozen (E1 engine XP, E2 templates, the two quests through the story factory, the app pages), or wait? Recommended: start the quests and E1 now; the rest after cutover.
10. **Bren.** With a made hero in the fourth seat, where is the company's sergeant? (Zoya: one clause, but it is the board's.) Recommended: Zoya drafts two or three one-line answers for you to pick from.
11. **The newcomer's sleeve.** The company's own wear a cross on the sleeve, and a bare sleeve is a question every stranger is asked (Zoya; 0116 q8, left for this moment, comes due now): does the newcomer get one when signing, or earn it in the prologue? Recommended: earned at the end of quest 2, as the level 3 page's last line.
