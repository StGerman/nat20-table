# Where a character lives

Status: Proposed. Decision: 0116 (Proposed). Docs only: no task rows and no code until Stas picks an option (§6).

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
| 13 | portraits: `worlds/wend/portraits/` (18 people) and `game/src/page/portraits/` (party, goblin, wolf, three Mill people again) | faces | app through `/art`; the face is found by guessing a file name from handle or kind (`faceFiles`) |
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
1. **The party is not in the world.** NPCs have one record each; the four characters the player meets most have none. No `heard`, and the face comes from a file-name convention, not a field.
2. **The `portrait` field has no reader.** `pack:check` checks the file exists; the art route finds faces by guessed name. Two sources of truth that agree by luck.
3. **A creature that becomes a person keeps its creature's face and look.** The yard goblin that yields gets Snitt's name, not his record (build thread, text scenes).
4. **Bren has no pronouns** where the other three have them. (Maybe deliberate, since the human plays Bren their own way; not written anywhere.)

## 4. Goals

1. **Write each fact once.** A character's name forms, look, face and personality live in one place; a pack names the character by id and never copies them.
2. **The engine gets only what it rules on.** Build or stat block, place, attitude, carries, deeds remembered. Everything else is text for the Narrator or the AI player (agents over determinism, Stas 11-18).
3. **Party members and NPCs are the same kind of thing to a player.** The app's people page shows both from the same fields (names, look, face, heard).
4. **Rule 3 holds by file, not by care.** Player-visible lines (look, heard, remembers) and DM-only text (the brief) never share a field; an AI player's card reaches only that player and the Narrator.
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
- **The party joins the world.** One `worlds/wend/party.json` with one record per member: handle, pregen id, `name`, `name_ru`, `names`, pronouns, look, `look_ru`, portrait. One `worlds/wend/cards/<handle>.md` per member. A pack's `party[]` keeps only `{handle, seat}` (and order). The pregen's `name` stays: it is the engine's; the table checks it equals `names[0]`.
- **One DM brief per person: who they are, not what they want this trip.** `prose/npcs/*.md` move to `worlds/wend/people/<id>.md`, holding who the person is, their voice and the detail they are remembered by (Zoya: a pack may change what a person wants, never how they speak). What a person wants on one quest, and any clock they keep, moves to that quest's own prose: Odda's "Wants", "On the cards" and "Keeps the days" go word for word into Fair in Wend's prose, and The Way Back gets its own short turn for her (today it carries a stale copy of Fair in Wend's want). `notes` stays or goes (§6 q5).
- **The brief stays out of every player view.** Briefs hold what a person hides and lore the party has not learned; today the folder keeps them safe. In the world folder they sit beside player-visible look and heard, so `pack:check` tests that no brief path is read into a player prompt or a seat event, instead of trusting the reader.
- **Pack `npcs[]` keeps only what is the pack's:** `person`, its own title forms, which creatures are the person. No `name`.
- **One face folder.** Every person and party face in `worlds/wend/portraits/`; the page folder keeps only kind faces (goblin, wolf). The art route reads the record's `portrait`, guessing only for nameless kinds.
- No contract change. The engine reads `npcs.json` as today.

Pro: removes all seven duplications and gaps 1 and 2 with file moves and two reader changes; nothing new to learn. Con: a person is still two files (JSON record + brief), so an author edits both; one new piece of writing is owed (Odda's turn in The Way Back).

### B. One text file per character, like scenes

`worlds/wend/people/<id>.md` and `worlds/wend/party/<handle>.md`: a front-matter header with today's typed record (#5, or #3 for the party), then the brief (NPC) or the card (party). `npm run pack:people` generates `npcs.json` and `party.json` from the headers, as `pack:places` generates scene anchors; `pack:check` fails on stale.

Pro: one file per character, the same shape as a text scene. Con: a generator and a stale check for little gain, because the record is mostly typed data the engine and app read (names, look, the per-deed `remembers` lines of 15 people) that would sit in YAML instead of JSON; it mixes player-visible header lines and DM-only body in one file, so Rule 3 rests on the generator. More to build and review than A for the same result at the table.

### C. One typed record with everything

Voice, wants, knows as fields. Rejected up front: it turns the Narrator's prose into schema the engine never reads, against agents over determinism.

**Recommendation: A.** The cynical reading is that characters don't have a format problem, they have a copy-paste problem, and A fixes that with moves. B is worth it only if authors start writing many people by hand; revisit then.

## 6. Questions for Stas

1. **A or B?** Recommended A.
2. **Where the party lives:** `worlds/wend/` beside the people (recommended: the Undersigned and the Mill are both in Wend today) or top level beside `pregens/` (if a second world is coming soon).
3. **Torva's own-move line** (AGT-99 put it in the Fair in Wend card only, table #373, 11-13): keep it in her one card for every pack with "On the road," cut, so it reads as her temperament (recommended, Zoya: Story-space 1, never a passenger), or keep it Fair in Wend only, as a pack turn. Either way the Mill and The Way Back prompts change if it spreads: her threat at Snitt's interrogation is new ground, and the next Mill run reads it.
4. **Odda's quest-bound text** ("Wants", "On the cards", "Keeps the days"): word for word into Fair in Wend's prose, plus a new short Way Back turn (recommended, Zoya; MAP-30 is partial and that text already passed her and Vera), or all into her one brief.
5. **`notes`:** keep it as the one-line summary in the DM view (recommended: the DM view already reads it for people without a brief) or drop it where a brief exists.
6. **Bren's pronouns:** leave them out on purpose and say so in the record (recommended), or add them.

Gap 3 (a creature that becomes a person keeps its old face) is the text-scenes build's `becomes` tool; it is listed here so it is not lost, not solved here.

## 7. What it costs

Option A, after Stas's yes: one rows PR by Yan, then about three PRs: party into the world (party.json, cards, pack readers, `pack:check`), briefs and pack `npcs[]` trimmed, faces into one folder with the art route reading `portrait`. No contract change, no engine change. The prompts see the same text except where q3 and q4 change it (Torva's line in two packs, Odda's turn in The Way Back); the next scheduled Mill and Way Back runs read those. Option B adds a generator PR and its stale check.

## 8. Read by

Zoya, board check (cloud fallback, 2026-12-05), in short: Option A holds for names, faces and looks, and broke at Odda in The Way Back, whose shared brief carried Fair in Wend's want into the quest that pays off Fair in Wend's debts. Folded in: briefs hold who a person is and their voice, a quest's prose holds what they want and the clock (§5 A); a `pack:check` test keeps briefs out of player views; q3 and q4 take her answers. She also proposes the person file as the home for the bible's "Building with them" checklist (one want, right and ugly, the custom they bend, can they yield), in the DM-only part: left to Stas, not in scope here. Her full answer is quoted in the PR.

## 9. Sources

- Repo at main a2fffae: `scenarios/*/adventure.json` and `campaign.json` (`party`, `npcs`, `stat_blocks`, `glyphs`), `scenarios/*/cards/`, `scenarios/*/prose/npcs/`, `worlds/wend/npcs.json`, `worlds/wend/company.json`, `worlds/wend/deck/`, `pregens/`, `crates/nat20-world/src/npcs.rs`, `game/src/pack/campaign.ts` (`peopleBook`), `game/src/ui/people.ts`, `game/src/page/portraits.ts`, `game/src/seat-wire/art.ts`.
- Decision 0115 and `docs/design/text-scenes-design.md` (table #599): the line between text and data.
- MAP-38 people records (table #525).
