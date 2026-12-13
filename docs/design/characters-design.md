# Where a character lives

Status: Proposed; Stas answered its six questions on 2026-12-05 (§7), then gave three inputs that reshape the target (§6 v2, 10:30Z): any character at any table, the world is the pack, the quest is the unit; and answered §7 q7 to q9 at 10:40Z. Accepted on merge. Decision: 0116 (Proposed). Task rows: table #618, rewritten for v2.

## 1. What Stas asked (thread, 2026-12-05)

«Да а как мы сейчас храним персонажей какой формат, я бы сделал упражнение как с хранением сцен посмотрел что есть сейчас и потом подумал что мы хотим и какие наши цели.» The same exercise as decision 0115 for scenes: what exists, what we want, then options.

## 2. What exists (main a2fffae)

A character is joined by one id (a party handle such as `torva`, a person id such as `osric_hale`). Fourteen places hold something about one.

| # | Where | What it holds | Who reads it |
| --- | --- | --- | --- |
| 1 | Core registry (fork `demo`, `assets/registries/`) | species, class, background, items, monster stat blocks | engine |
| 2 | `pregens/*.json` (4) | a party member's build: abilities, choices, skills, equipment, money; also `name` | engine |
| 3 | pack `party[]` in `adventure.json` / `campaign.json` (3 packs) | handle, seat, card path, pronouns, `names` (every form), `name_ru`; `look`/`look_ru` only in the two Wend packs | table: seat, name matcher, people card |
| 4 | pack `cards/<handle>.md` (3 packs × 4 = 12 files, 26 KB) | personality: goal, temperament, quirk, with the party, voice, talk and silence, voice in Russian | the AI player who plays it (whole card in its prompt) |
| 5 | `worlds/wend/npcs.json` (18 people) | name, `name_ru`, `names`, look, heard, people, portrait, remembers (per deed), monster, place, anchor, attitude, carries, `notes` | engine (nat20-world): placement, matcher, memory, carries; player view gets look, heard, remembers; DM view gets `notes`; table: Russian lines |
| 6 | pack `npcs[]` | Mill: `person` + its own title forms («староста») + prose path + which scene creatures are the person. Wend packs: id + `name` + `name_ru` + prose path | table (skeleton reader fills names from #5) |
| 7 | pack `prose/npcs/*.md` (8 files, 1,800 words) | DM brief: who, voice, wants, knows, how a check plays, afterwards | Narrator only |
| 8 | scene `creatures[]` with `npc` | placement of a person in a scene | engine |
| 9 | campaign `stat_blocks` | named foe kinds ("Grey wolf", "Cudgel man"), carries | engine |
| 10 | `worlds/wend/company.json` | who rides with the wagon (Gwyn's dog, Tam) and when | engine |
| 11 | deck cards `cast[]` | who a road card brings (25 of 39 cards) | engine, Narrator |
| 12 | pack `glyphs` | turn-order glyph per party handle | table |
| 13 | portraits: `worlds/wend/portraits/` (18 people) and `portraits/` (was `game/src/page/portraits/` until CON-56; party, goblin, wolf, three Mill people again) | faces | app through `/art`; the face is found by guessing a file name from handle or kind (`faceFiles`) |
| 14 | run time: engine session, world memory, player notes, transcript | HP, conditions, the dead, what a person remembers, an AI player's notes | engine, Narrator, players |

Text scenes (table #599, accepted in thread, not merged) add a fifteenth: a scene's "Who is here" sentences and its header's `here` / `later` person ids.

## 3. What is wrong with it

**The format is mostly fine; the copies are not.** The split already follows 0115's line: the engine gets typed fields it rules on (build, monster, place, carries, deeds remembered), the Narrator gets prose (#7), the AI player gets prose (#4). Moving characters to "text the Narrator reads" buys little, because the Narrator already reads text. What hurts is where things are copied and where they are missing.

Duplications:
1. **The party is written three times** (#3), once per pack, and already differs: the Mill has no `look` for anyone (the build thread is copying Wend's looks in now, which makes it the third copy of each line).
2. **The cards are written three times** (#4) and have drifted: Torva's card in Fair in Wend has a road line ("settle it her own way…") the other two do not.
3. **Odda's DM brief is written twice** (#7, Fair in Wend and The Way Back) and differs by a paragraph ("Keeps the days").
4. **Wend packs repeat a person's name** (#6 `name`, `name_ru`) that the world record (#5) already has.
5. **Three Mill faces sit in two folders** (#13: Osric, Bertil, Wenna).
6. **A person has two DM briefs** for Odda and Fenn: `notes` (#5) says "her prose is the pack's file".
7. **Bren's name is in three places**: the pregen, the card's heading, `party[].names`.

Gaps:
1. **The party is not in the world.** NPCs have one record each; the four characters the player meets most have none, so the Mill shows no look for them and their faces sit beside the page, not in the world.
2. **The `portrait` field has no reader.** `pack:check` checks the file exists; the art route finds faces by guessed name (`<id>.jpg`). All 18 records say exactly that name, so the field repeats the convention.
3. **A creature that becomes a person keeps its creature's face and look.** The yard goblin that yields gets Snitt's name, not his record (build thread, text scenes).
4. **Bren has no pronouns** where the other three have them. (Maybe deliberate, since the human plays Bren their own way; not written anywhere.)

## 4. Goals

1. **Write each fact once.** A character's name forms, look, face and personality live in one place; a pack names the character by id and never copies them.
2. **The engine gets only what it rules on.** Build or stat block, place, attitude, carries, deeds remembered. Everything else is text for the Narrator or the AI player (agents over determinism, Stas 11-18).
3. **Party members and NPCs are the same kind of thing to a player.** The app's people page shows both from the same fields (names, look, face). `heard` stays the NPCs' only: a companion is never someone the party has only heard of.
4. **Rule 3 holds by file, not by care.** Player-visible lines (look, heard, remembers) and DM-only text (the brief) never share a field; an AI player's card reaches only that player (and, on main, the human's suggest and describe helpers; never the Narrator).
5. **A scene only names people.** Nothing about a person lives in a scene file (fits 0115): the scene says who is here, the record says who they are.
6. **A pack can still turn a person its own way,** in the pack's own text, without editing the person.

Scope litmus, five things Stas could type at the table and where today's storage answers:
- "Who is Torva?" — the people card: answers in Wend, empty look in the Mill (gap 1). Option A or B answers everywhere.
- "Как выглядит староста?" — answers (#5).
- "Это тот самый гоблин из двора?" — the yielded goblin's face (gap 3): none of the options fix it alone; it is the `becomes` tool's job.
- "Что Одда о нас думает?" — answers (#5 remembers).
- "Snitt, where's your boss?" — the Narrator's brief (#7): answers.

## 5. Options

### A. Kill the copies, keep the formats (recommended)

Move, don't redesign.
- **The party joins the world.** One `worlds/wend/party.json` with one record per member: handle, pregen id, `name`, `name_ru`, `names`, pronouns, look, `look_ru`. One `worlds/wend/cards/<handle>.md` per member. A pack's `party[]` keeps only `{handle, seat}` (and order). The pregen's `name` stays: it is the engine's; the table checks it equals `names[0]`.
- **One DM brief per person: who they are, not what they want this trip.** Each of today's `prose/npcs/*.md` splits in two. What lasts (who the person is, their voice, the detail they are remembered by) moves to `worlds/wend/people/<id>.md`, once (Zoya: a pack may change what a person wants, never how they speak). What belongs to one quest (what they want on it, any clock they keep, what they know of its trouble, how its checks play) stays in that pack as the person's turn, `prose/npcs/<id>.md`. Odda's "Wants", "On the cards" and "Keeps the days" stay word for word in Fair in Wend's turn, and The Way Back gets its own short turn for her (today it carries a stale copy of Fair in Wend's want). `notes` stays or goes (§7 q5).
- **The brief stays out of every player view.** Briefs hold what a person hides and lore the party has not learned; today the folder keeps them safe. In the world folder they sit beside player-visible look and heard, so `pack:check` tests that no brief path is read into a player prompt or a seat event, instead of trusting the reader.
- **Pack `npcs[]` keeps only what is the pack's:** `id`, its own title forms, which creatures are the person. No `name`, and no `person`, which always equals `id` (§6.7).
- **One face folder, by name.** Every face in `worlds/wend/portraits/`: a person's and a party member's as `<id>.jpg`, a kind's as today (`goblin.jpg`, `wolf.jpg`). The `portrait` field goes: the file name is the id, which is already how the art route finds a face (it looks in the world's folder first), so the route needs no change.
- No contract change. The engine reads `npcs.json` as today.

Pro: removes all seven duplications and gaps 1 and 2 with file moves and two reader changes; nothing new to learn. Con: a person is still two files (JSON record + brief), so an author edits both; one new piece of writing is owed (Odda's turn in The Way Back).

### B. One text file per character, like scenes

`worlds/wend/people/<id>.md` and `worlds/wend/party/<handle>.md`: a front-matter header with today's typed record (#5, or #3 for the party), then the brief (NPC) or the card (party). `npm run pack:people` generates `npcs.json` and `party.json` from the headers, as `pack:places` generates scene anchors; `pack:check` fails on stale.

Pro: one file per character, the same shape as a text scene. Con: a generator and a stale check for little gain, because the record is mostly typed data the engine and app read (names, look, the per-deed `remembers` lines of 15 people) that would sit in YAML instead of JSON; it mixes player-visible header lines and DM-only body in one file, so Rule 3 rests on the generator. More to build and review than A for the same result at the table.

### C. One typed record with everything

Voice, wants, knows as fields. Rejected up front: it turns the Narrator's prose into schema the engine never reads, against agents over determinism.

**Recommendation: A.** The cynical reading is that characters don't have a format problem, they have a copy-paste problem, and A fixes that with moves. B is worth it only if authors start writing many people by hand; revisit then.

## 6. The target format (v2, with Stas's three inputs)

Stas, 2026-12-05 10:30Z, after reading v1 of this section:
1. **Any character at any table.** A character editor will come; the party is not the adventure's. Lay the base now.
2. **The world is the pack.** One pack per world, not one per adventure: Wend is one pack.
3. **The quest is the unit of story.** The Mill is a quest; Odda and the grain is a quest; Fenn's salt is a quest. A person's turn belongs to a quest, not to a pack.

So the format has three owners: a **character** (anyone's, any world), a **world** (the pack: map, places, people, scenes, quests), and a **table** (who sits, who is human, in which order: the run's, not the content's).

### 6.1 The tree

```text
characters/<id>/                 NEW, replaces pregens/, the packs' party[] records and cards/
  build.json                     today's pregen, word for word: the engine reads it
  character.md                   header: who they are to everyone; body: the card (the AI player's prompt)
  face.jpg
worlds/wend/                     THE PACK
  world.json                     NEW: title, licence, lore, glossary_ru, anchors_ru, named foe kinds (stat_blocks), the default table; `glyphs` too, until the frozen page that uses them goes
  lore.md                        today's lore/the_wend_valley.md
  map.json goods.json customs.json margin-notes.json company.json places/   as today
  npcs.json                      as today, less `portrait`
  people/<id>.md                 who a person is, their voice (DM only)
  portraits/<kind or id>.jpg     people's and kinds' faces
  scenes/<id>.md                 every scene of the world, text (decision 0115), flat
  deck/                          drawn scenes by zone (decision 0109)
  quests/<id>.md                 NEW: a quest
scenarios/                       GONE, once its three packs are quests
```

### 6.2 A character: `characters/<id>/`

The unit a character editor writes: one folder, nothing about any world in it but the card's words.

```markdown
---
name: Torva
name_ru: Торва
names: [Torva, Торва, Торвы, Торве, Торву, Торвой]
pronouns: she/her
look: A tall woman with a greataxe and no armour, who hums the company's marching song and gets the second verse wrong.
look_ru: Высокая женщина с большим топором и без доспехов; напевает походную песню отряда и путает второй куплет.
---

# Torva

(today's card: Goal, Temperament, Quirk, With the party, Voice, Talk and silence, Voice in Russian)
```

- `build.json` is today's `pregens/barbarian_l2.json` word for word, its `id` unchanged; its `name` equals the header's. The server's pregen directory becomes `characters/` (a path in `paths.rs` and a line in protocol.md; no wire change), so the engine builds it as today.
- The header is what anyone may see (Rule 3: player view); the body goes only into the prompt of the AI player who plays the character, and the human's suggest and describe helpers, as today. The Narrator gets names, pronouns and look from the header.
- Bren has no `pronouns`, on purpose (§7 q6).
- **The card is world-free; the world ties a character to it** (Zoya, by Compass "placing a person" 3: every party member gets a cell). Three parts:
  - `worlds/wend/company.md`, written once: the Undersigned's sheet, sign, custom and reading rule, which today sit in the lore and are copied into every card. The Narrator and every AI player read it.
  - The card's "With the party" without the world and without names: "follows whoever calls the fight", "teases whoever keeps the notebook".
  - What ties each character to Wend (their compass cell, the customs they keep and bend, their line on the company's sheet), in `company.md` under their name: today's text for the four. A character from the editor has it listed as owed until written, like a missing face.
- How a stranger joins the Undersigned, and whether a bare sleeve gets a cross, is the producer's question (§7 q8). Zoya: "a newcomer is a change the company never signed for."
- A `look` stays world-free too: Torva's "the company's marching song" becomes "an old marching song".

### 6.3 The table: who sits

Not content: the run's. `world.json` names a default (`"table": {"party": ["torva", "bren", "maren", "ilsa"], "human": "bren"}`), the play command and later the lobby can name any characters instead. The order is the table's: the first AI is asked first on a drawn scene's decision, as today's `party[]` order does. A quest may name the smallest party it is written for; nothing more until a quest needs it. Until the first scene seats whoever the table names (text scenes generate the party's way in; the editor needs it), the play command refuses a character the first scene does not stand, in one plain line.

### 6.4 A quest: `worlds/wend/quests/<id>.md`

One file per quest, DM only. The header holds what the engine or the table reads; the text is the quest brief by the bible (Zoya's form: the giver and their want in one line, the stake seen before the ask, the deed that settles it, the one thing that goes stale), today's adventure prose, and each person's turn in this quest.

```markdown
---
id: the_silent_mill
title: The Silent Mill
title_ru: Тихая мельница
giver: osric_hale
follows: []
start: s1_village_green
scenes: [s1_village_green, s2_mill_road, s3_mill_yard, s4_captured_goblin, s5_mill_cellar, s6_wrap_up]
people: [osric_hale, bertil_pell, wenna_thorne, snitt, gritch]
---

## Brief

(giver and want, stake, settling deed, what goes stale)

**Carries in.** What the giver or the opening says of the quest before, and what they say when this quest is played alone ("they come recommended").

**Leaves.** Each deed this quest writes that nothing reads yet: owed, or struck with a reason. The season board's owed rows live here.

## How it runs

(today's prose/adventure.md)

## People in this quest

### Osric Hale

**Wants.** Wenna home, the wheel turning ... (today's turn: wants, knows and tells, hides, scenes)

### Snitt

(today's prose/npcs/snitt.md, less what lasts)
```

A road quest (Odda and the grain, Fenn's salt) adds its clock and contract to the header in the engine's own types, as today's `campaign.json` `world` block and `day_limit` hold them: `start`, `day`, `hour`, `route`, `caravan`, `escort`, `day_limit`, and which scene each place loads. The table writes the engine's `campaign.json` from that header, as `pack:places` writes scene files today, so the engine reads what it reads now. Odda's "Wants", "Keeps the days" and "On the cards" go word for word under her name in Odda and the grain; Fenn's salt gets its own turn for her.

- `follows` names the quests that come before this one: the one link between quests that no file shows. The deeds a quest reads and writes are not listed (Zoya: a copied list goes stale the first time a scene changes); `pack:check` works them out from the scenes' `if` and `remember`.
- **Titles belong to the person** (Stas, §7 q7): «староста», «мельник» and their forms join the person's `names` in `npcs.json`, and the quest names none. MAP-38 kept them in the pack for fear of a false underline: "the miller's apprentice" on a Wendford card would link to Bertil. That link is true (Wenna is Bertil's apprentice), so nothing is lost. A quest whose deeds change a person's standing adds the new title to the record through its deed, as the bible's compass says (Zoya).

What the pack's `npcs[]` held moves: `id` into `people`, the title forms into the person's `names`, the `creatures` map into the scenes' headers (`here` / `later`, decision 0115), the turn into "People in this quest".

### 6.5 People and faces

As v1: `npcs.json` stays the engine's record, less `portrait`; `people/<id>.md` holds who a person is and their voice, once; the quest holds what they want in it. Faces by name: people and kinds in `worlds/wend/portraits/`, a character's in its folder; the art route looks in both.

### 6.6 Who reads what

| Reader | Reads |
| --- | --- |
| Engine | `characters/<id>/build.json`; `npcs.json`; the `campaign.json` the table writes from a road quest's header; scene files as 0115 has them |
| Table | the table (who sits); character headers; the quest header (scenes, people, titles, clock) |
| Narrator | the quest's text; for each person in `people`: `people/<id>.md` then their turn; character names, pronouns and look; `notes` in the DM view as today |
| AI player | its own character's card and its sheet; nothing from `people/` or `quests/` |
| App | names, look, remembers, heard through the seat wire as today; faces through `/art`, gated as today |

### 6.7 What the checks hold

1. Every character folder has a build, a header with `name` equal to the build's, and a card with every section.
2. Every id in a quest's `people` has an `npcs.json` record; every scene in `scenes` exists.
3. A missing face is listed, not refused.
4. No sentence of `people/` or `quests/` reaches a player prompt or a seat event: a test with no model (Rule 3).
5. The `campaign.json` the table writes from a road quest equals today's, byte for byte, the day it lands.
6. A deed written and never read by any quest is listed, as `check_deeds_written` already refuses one read and never written (Zoya).

### 6.8 What "any character" breaks in today's content

- **The deck's notes name the companion who speaks, 47 times** ("Maren speaks for mercy", "Bren speaks: they swung first"). At a table without Maren, the handrail lands on an empty chair; with Bren as the human, the Narrator speaks for the human's character (bible guardrails 1 and 8, Story-space 7). A note names the stance instead ("the companion who keeps mercy to the yielded"); the Narrator gives it to the seated AI whose card fits, by judgement, with no mechanism built for it. This rides the cards-become-scenes rewrite of every scene's text (MAP-43), not a pass of its own (§7 q9).
- **The lore's line on how Torva, Maren and Ilsa read** assumes Bren is the human. The Narrator gets such lines only for AI seats.

### 6.9 Order of the move

Moving three packs into one world touches every reader, fixture and play command, and the scenes move anyway when cards and scenes become text (decisions 0109, 0115: MAP-41 to MAP-44 rewrite every scene file). So, to move each file once:

1. **Characters** first: `characters/<id>/` with build, header, card and face; `world.json`'s default table; the packs' `party[]` and `cards/` go. This is the editor's base and stands on its own. Lands after the text-scenes stack (table #604 changes the same pack reader).
2. **People**: `people/<id>.md`, `portrait` out, faces by name. As v1's MAP-48 and MAP-49.
3. **Quests and the world as the pack**: with the cards-become-scenes conversion, each pack becomes `worlds/wend/quests/<id>.md` and its scenes land in `worlds/wend/scenes/` as they are converted to text. The two Wend packs go first; the Mill becomes the third quest when its scenes convert, which has no row yet, and `scenarios/` goes with it. The company (`company.md`, world-free cards) is its own step, since it is new prose that changes every AI player's prompt.

## 7. Questions, answered

Stas, 2026-12-05 10:05Z: «по вопросам все Ок идем по рекомендациям». Every question below takes its recommended answer.


1. **A or B?** Recommended A. **Answer: A.**
2. **Where the party lives:** `worlds/wend/` beside the people (recommended: the Undersigned and the Mill are both in Wend today) or top level beside `pregens/` (if a second world is coming soon). **Answer: `worlds/wend/`; superseded at 10:30Z by "any character at any table": characters live in `characters/<id>/`, outside any world (§6.2).**
3. **Torva's own-move line** (AGT-99 put it in the Fair in Wend card only, table #373, 11-13): keep it in her one card for every pack with "On the road," cut, so it reads as her temperament (recommended, Zoya: Story-space 1, never a passenger), or keep it Fair in Wend only, as a pack turn. Either way the Mill and The Way Back prompts change if it spreads: her threat at Snitt's interrogation is new ground, and the next Mill run reads it. **Answer: one card, "On the road," cut.**
4. **Odda's quest-bound text** ("Wants", "On the cards", "Keeps the days"): word for word into Fair in Wend's prose, plus a new short Way Back turn (recommended, Zoya; MAP-30 is partial and that text already passed her and Vera), or all into her one brief. **Answer: Fair in Wend's turn word for word, and a new Way Back turn.**
5. **`notes`:** keep it as the one-line summary in the DM view (recommended: the DM view already reads it for people without a brief) or drop it where a brief exists. **Answer: keep.**
6. **Bren's pronouns:** leave them out on purpose and say so in the record (recommended), or add them. **Answer: none, on purpose, said in the record.**

Asked after §6 v2 (2026-12-05), recommendations first. Stas answered at 10:40Z: q7 against the recommendation, q8 and q9 as recommended.

7. **Titles («староста»):** stay with the quest, as MAP-38 decided (recommended: no false underline on cards that don't cast the person), or move to the person, as Zoya would. **Answer: to the person.**
8. **How a stranger joins the Undersigned** (a character from the editor): decide later, when the editor is built (recommended: nothing waits on it; until then the four are the table). **Answer: decide later.**
9. **The deck's companion notes** become stances a seated AI takes: in the cards-become-scenes rewrite (MAP-43), not a separate pass (recommended: every scene text is rewritten there anyway). **Answer: in MAP-43.**

Gap 3 (a creature that becomes a person keeps its old face) is the text-scenes build's `becomes` tool; it is listed here so it is not lost, not solved here.

## 8. What it costs

Rows by Yan (table #618), one after another, since all touch the pack reader and `pack:check`:

| Row | Step | Build | Stas's review |
| --- | --- | --- | --- |
| MAP-47 characters are anyone's | 1, after table #604 | 33–48 USD | 0.75–1.0 h |
| MAP-48 people (and Odda's Way Back turn, P1) | 2 | 22–32 USD | 0.5–0.75 h |
| MAP-49 faces by name | 2 | 12–18 USD | 0.25–0.3 h |
| MAP-51 the company written once | 2 | 15–22 USD | 0.5–0.75 h |
| MAP-50 quests and the world as the pack | 3, after MAP-41 to MAP-44 | 38–54 USD | 0.75–1.0 h |
| MAP-43 notes become stances | inside its rewrite | +3–5 USD | +0.1–0.2 h |

Total 123–179 USD and 2.85–4.0 h of Stas's review. No contract change. No run bought: the changed prompt lines are read by runs already planned (AGT-160's Mill runs, AGT-165's Way Back half).

## 9. Read by

Zoya on §6 v2 (cloud fallback, 2026-12-05): the quest file is the right home for her brief and each person's turn. Folded in: `follows`, no deed list in the header, "Carries in" and "Leaves" in the brief, written-never-read deeds listed by `pack:check`, the three-part answer to the card hole, the world-free look, and §6.8 (the deck notes and the lore line). Her one break, "the companion who speaks at a hard choice is named, not seated", is §6.8 and §7 q9. Her view on titles is §7 q7.

Zoya, board check (cloud fallback, 2026-12-05), in short: Option A holds for names, faces and looks, and broke at Odda in The Way Back, whose shared brief carried Fair in Wend's want into the quest that pays off Fair in Wend's debts. Folded in: briefs hold who a person is and their voice, a quest's prose holds what they want and the clock (§5 A); a `pack:check` test keeps briefs out of player views; q3 and q4 (§7) take her answers. She also proposes the person file as the home for the bible's "Building with them" checklist (one want, right and ugly, the custom they bend, can they yield), in the DM-only part: left to Stas, not in scope here. Her full answer is quoted in the PR.

## 10. Sources

- Repo at main a2fffae: `scenarios/*/adventure.json` and `campaign.json` (`party`, `npcs`, `stat_blocks`, `glyphs`), `scenarios/*/cards/`, `scenarios/*/prose/npcs/`, `worlds/wend/npcs.json`, `worlds/wend/company.json`, `worlds/wend/deck/`, `pregens/`, `crates/nat20-world/src/npcs.rs`, `game/src/pack/campaign.ts` (`peopleBook`), `game/src/ui/people.ts`, `game/src/page/portraits.ts`, `game/src/seat-wire/art.ts`.
- Decision 0115 and `docs/design/text-scenes-design.md` (table #599): the line between text and data.
- MAP-38 people records (table #525).
