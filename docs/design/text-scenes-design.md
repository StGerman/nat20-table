# A scene is text, and the Narrator stands it

Status: Proposed; Stas answered its six questions on 2026-12-04 (§9), accepted on merge. Decision: 0115 (Proposed). Amends `docs/design/cards-become-scenes-design.md` (decision 0109) before any of its rows is built. Task rows follow in their own PR; Yan reprices MAP-41 to MAP-43 there.

## 1. What Stas asked (thread, 2026-12-04)

1. A scene stays simple to write: text only. The Narrator's work is to tell the scene, and to fit the scene to the situation and the situation to the scene.
2. Challenge the scene file: what of `s3_mill_yard.json` is needed, what is the smallest set, can the JSON go.
3. Of the two ways offered (a text header a generator turns into the scene file; the Narrator stands the scene itself), the second, at once.
4. The migration of every card to a scene is already planned, so this is that migration's format, not a format beside it.

## 2. Facts checked on main (7e3b214)

- **What is written by hand today.** 14 scene files, 1,621 lines of JSON. Anchors are already generated from the place records (MAP-39). The rest is hand-written: who stands where, the fights, the checks, the spawns.
- **The Wend packs are most of the way there.** Six of their eight scene files hold anchors, a `party_start` and at most one check. Their road fights are already stood by the Narrator: `place_creature` from the pack's creature list (`stat_blocks`), then `start_fight`. The Narrator calls several tools in one response (`parallel_tool_calls`).
- **The Mill is the hard case.** It has no creature list, so its Narrator has neither tool. Its yard is 252 lines: anchors 83, creatures 100, one encounter 59, the rest 10.
- **What the Narrator's own fight lacks** (protocol §4.4): `start_fight` has no surprise, no surrender condition, no early end and no `on_end`, so it ends only when a side is down and writes no deed. `place_creature` has no `npc`, so a person the Narrator places has no face, no name forms, no `killed_<npc>` and no part in the picture pick.
- **What crosses scenes.** The yard's `snitt_yielded` and `yard_to_the_end` are read by two Wendford cards, the storeroom's picture and `worlds/wend/npcs.json`. No scene check writes a deed today (0 of 14); 0109 plans the first (`alehouse_talk`).
- **Scene checks.** 14, with DCs of 12, 13 and 17 among them. 13 set a session flag on success or failure and one sets off a hazard. The engine itself reads two of the flags (`party_ambushes` for the yard's surprise, `boss_warned` for a spawn); the Narrator reads the rest in `get_state`, the reeve's pay of 20, 30 or 40 GP among them. The Narrator's own check takes a DC from the ladder only (5, 10, 15 and up) and has no consequence. Nothing lets the Narrator deal a hazard's damage out of a fight.
- **The migration** (0109): all eight rows are `todo`, nothing is built. Its plan: 50 cards become scenes with typed `draw`, `problem` and `decision` blocks, and a generator writes 89 engine scene files, each "the base scene of its place plus its people". The base scene is hand-written JSON.
- **The engine's scene format stays.** `load_scene` takes one anchor in `party_start` for the whole party (the last anchor takes the rest). A scene of anchors and one `party_start` loads today.

## 3. The design

### 3.1 The line between text and data

**Text holds everything that lives and ends inside the scene. Data holds only what the engine or another scene reads later.**

| Today, in the scene file | In a text scene | Who does it |
| --- | --- | --- |
| `anchors` | the place record, as today | generated |
| `party_start` | the place's way in | generated |
| `creatures` | a sentence: who stands where | the Narrator, `place_creature` |
| `spawns` | a sentence: who comes, and when | the Narrator, `place_creature` in the fight |
| `encounters`: participants, surprise, surrender, early ends | sentences: how the fight starts and how it can end | the Narrator, `start_fight` with the fight's terms (§3.4) |
| `encounters[].on_end` | the header's `on_end`, in today's type | the engine, on the end it ruled (§3.5) |
| a check a deed or coin hangs on | the header's `checks`, in today's type | the engine, as today |
| any other check | a sentence: what can be tried, how hard, and what it brings | the Narrator: a ladder check, then `remember` |
| `hazards` | not covered (§7, hole 1) | |

The engine still resolves every roll and holds every state (Rule 4). What moves to the Narrator is the reading of the scene.

### 3.2 The file

One file per scene, `scenes/<id>.md`: a short header, then today's prose with one part added, "Who is here". The Mill yard, with every line of today's prose kept and only the ids that pointed into the JSON reworded:

```markdown
---
place: mill_yard
title: The mill yard
later: [snitt]
on_end:
  - when: surrender
    remember: snitt_yielded
  - when: won
    remember: yard_to_the_end
---

**Read aloud.** (as today)

**What the characters can notice** (as today)

**Who is here**

- Four goblin warriors (`goblin_warrior`): two at the woodpile, two at the mill door.
- Three wolves (`wolf`) at the kennel.

**Running it**

- Start the fight as soon as anyone attacks, or as soon as the goblins see the party. If the party ambushes (`party_ambushes`, from the scouting on the road), start it when the party acts, with the goblins and wolves surprised.
- The goblins yell to each other in Goblin, shoot from the woodpile and send the wolves in. They don't run.
- The fight can end by surrender when one of the seven is left standing. If that one is a goblin, it can throw down its blade and beg in broken Common. End the fight by surrender if the party accepts it. That goblin is Snitt from then on. A wolf never surrenders: if the last one standing is a wolf, the fight goes on.
- After the fight there is nothing more in the yard. Raising the sluice gate starts the wheel again, which the village will hear.
- The scene ends when the fight is over with the party standing and the party goes in through the mill door, on to `s4_captured_goblin`. A goblin that surrendered comes with them as their prisoner.
```

The 252 lines of JSON become eight header lines and two sentences of "Who is here"; the rest is the prose the scene has today. The skeleton's scene entry (`adventure.json`) shrinks to the scene's id in the pack's order; `place`, `title`, the people and the exits move into the file.

As built (MAP-45): the header also takes what the skeleton entry held and the table still reads, all optional: `title_ru` (a Russian seat shows the title), `beat`, `target_minutes` (the run report) and `rest`; and `enter`, the place anchor the party comes in by, for a place with more than one door (without it, the place's first door or edge). The exits are sentences with the next scene's id in backticks, as in the last line above: the Narrator already reads exits as text, and only the scripted Narrator read `carry`. A person of `here` is placed under their own id as the handle, whatever handle the Narrator gives, because the seat's person card and the world find a person by it; a person who already stands in the scene (carried in, or stood by the world) counts for the guard and is not placed twice; a creature that came to be a `later` person stays that person when it is carried into the next scene.

### 3.3 Standing the scene

1. The table loads the bare scene of the place (anchors and the way in), generated by `pack:places`. No file is written by hand.
2. Before the opening is told, the Narrator places who the text says is there: one `place_creature` each, in one response.
3. The header names its people in two lists. `here` stand at the opening: each is placed with `npc`, so the face, the name forms, `killed_<npc>` and the picture pick work as for a scene creature today, and the engine refuses to place one the world remembers dead, as `load_scene` leaves one out today. `later` may come or come to be (Snitt is whichever goblin yields): their prose is in the Narrator's brief, nothing is placed for them, and when a creature becomes one the Narrator says so once (`becomes{handle, person}`, a tool of the table: the seat's name and face follow). The engine learns nothing new there: today's yard gives its goblins no `npc` either.
4. The table refuses the opening narration while a person of `here` does not stand in the scene and is not dead. This is the one guard, and it reads only the header. Nameless creatures have none: their number is the Narrator's reading of the text.
5. The name given at placement is what the seat's lists call the creature. This is where decision 0114's dressing happens: `dress` right after the placement, no change to that design.
6. The Narrator fits the scene to the situation: a goblin the party saw run from the road may be missing from the yard, and the text need not foresee it.

### 3.4 A fight's terms, said before Initiative

`start_fight` takes, besides its participants, what a scene file's encounter holds today, all optional: which side is surprised, the condition under which a side can give up (the scene file's three kinds: at most N standing, a share of Hit Points, a leader down), and whether the foes may flee. The Narrator reads them from the text and sends them once, before Initiative; the engine holds the fight to them, exactly as it holds an authored encounter. `offer_surrender` and `end_combat` then work as they do today, the human's yes to a surrender included. This is the stake's principle (decision 0083): the terms are said before the roll, and the engine rules.

Two limits:
- **Surprise rests on a roll.** The Narrator names a side surprised only when a check the engine rolled, in this scene or an earlier one, says so: a set flag, or a successful check in the log. This reverses "the DM never names who is surprised" (protocol §4.4, decision D4); the engine still rolls the Disadvantage. Nothing at the table enforces the limit; Dina reads it against the log.
- **A decision's fight keeps its own terms.** In a drawn scene, a fight that includes a person one of the decision's choices names for its fight takes that choice's terms, not the Narrator's, so 0109's rule 9 settles the same fight the choice would have started.

### 3.5 Deeds stay the engine's

A deed is a link another scene reads. Zoya's rule, from her read of the first draft (§11): **a deed that one of the engine's own outcomes decides, a fight's end or a check's success, is written by the engine on that outcome.** The Narrator never says a deed happened.

- The header's `on_end` is today's list, in today's type, less the handles: `surrender` holds when the fight ended in surrender, `won` for any other party win, the first that holds writes its deed and no other does. A surrender the party refuses and then fights out writes `yard_to_the_end`, as today.
- **Which fight.** Today the encounter's own list of participants says which fight the rules belong to, and the engine refuses a `start_fight` that would take one of them early. A text scene has no such list, so the rule is the engine's: the table sends the header's `on_end` with every fight the Narrator starts in the scene, and the engine reads it only at a party win that leaves no hostile creature standing in the scene. A first fight with one wolf writes nothing; the fight that clears the yard, or ends it in surrender, writes its deed, and then the rules are spent.
- **No flight from such a fight.** A flight is a party win in the engine's log, so `won` would write `yard_to_the_end` over goblins that live. A fight that carries `on_end` therefore takes no `end_reasons`; the engine refuses them together.
- A check that writes a deed stays a typed check in the header, in today's type, and the Narrator asks for it by its id as today. There is one planned (`alehouse_talk`, 0109 §7) and none on main.
- A check that only sets a flag for the Narrator to read later becomes a sentence, and the Narrator keeps what it brought with `remember`. The roll is in the log either way; what goes is the engine's own record of what the roll meant. Where coin hangs on it (the bargain on the green), the author keeps the typed check and its flag. Stas took this (§9, answer 2).

The first draft let the Narrator say when a listed deed happened. Zoya's read showed what that costs: a refused surrender fits neither worded condition, a forgotten deed cannot be written once the scene is gone, and a wrong one is kept for good and read aloud at Wendford as the world's memory.

### 3.6 What stays typed, and where the migration changes

- **`draw`** (zone, moment, `if`, `unless`): the engine draws by it. It stays data, in the header.
- **`decision`** (choices and their effects: coin, cargo, time, Exhaustion, deeds, a fight): the engine resolves it, and coin is never the Narrator's to name (protocol §4.10; the numbers rule). It stays data, in the header, in today's choice format.
- **`problem`** (the ask, what the world does if nobody acts, what settles it, the causes): it is prose already. It moves from a JSON block to the scene's text. `settled_by` stays keyed by choice id and `because` by deed id inside the text, so `pack:check` still finds a settling act for every choice and a cause for every deed read (0109 §8 rule 14).
- **The 89 generated scene files** stay generated, and each becomes the bare scene of its place with the typed `checks` copied in: the drawn scene's own and those of the pack's scene at that place, so a Wendford arrival still loads `alehouse_talk`. `pack:check` refuses an id both use. (`on_end` travels with the fight, §3.5.) "Plus its people" (0109 §7) becomes the Narrator's placement by §3.3. `pack:check` refuses a drawn scene whose `here` lacks whoever asks or a person a choice's fight names (0109 §3 rule 8).
- **A drawn scene at a place is told with the place's own scene text beside it,** so the Narrator of a Wendford arrival still has the alehouse (0109 §16, question 10).
- **MAP-41** becomes this file format; **MAP-43**'s 47 problem blocks become 47 texts; **MAP-44**'s "a base scene at each place" needs no writing, since a place record is enough.

So "can the JSON go": for a place's or a pack's own scene, yes, down to a header of a few lines. For a drawn scene, what a card's JSON holds today (the draw and the choices) stays, as a header over text. No scene file is written by hand in either.

## 4. Contract (Rule 1, Rule 3, Rule 4)

Two additions, in one PR, with fixtures and CHANGELOG lines:

1. `place_creature` gains `npc?`, a person id: DM-only, as a scene creature's.
2. `start_fight` gains `surprised?`, `surrender?`, `end_reasons?` and `on_end?`, in the scene file's own types. Protocol §4.4's "no surprise, no surrender condition and no early end" is rewritten. The Narrator's tool carries the first three; `on_end` comes from the scene's header through the table, never from the Narrator; a `surrender` rule with no `yielded` list holds for any surrender; the rules are read only at a party win that leaves no hostile creature standing in the scene; `on_end` with `end_reasons` is `bad_request`.

Rule 4 holds: no command sets a roll or its outcome. Rule 3: nothing new reaches a player view.

## 5. What is lost

1. **Repeatability.** The same scene can open with a different count or placement, and a fight's terms can differ between runs. Row 2 below measures it.
2. **The check at load.** `bad_scene` today refuses a wrong handle, anchor or encounter before play. A text scene keeps only: the header's schema, every id in backticks being a real creature-list entry, anchor of its place, person, scene, flag or deed, and every header deed being read somewhere.
3. **Surprise by the engine's own rule.** Today a flag decides it and the Narrator cannot name it. In a text scene the Narrator names it, and only the prompt and Dina hold it to a roll (§3.4).
4. **Authored DCs off the ladder** (12, 13, 17) and the once-per-scene limit, for every check that is not in a header. The text says "DC 15" and "he is asked once"; the Narrator keeps to it or does not.
5. **Time at the opening:** one more model response and one engine call per creature. The terra card bench measured a median of 2.4 to 3.8 s a call (decision 0112).
6. **The model-free replay of the Mill.** The scripted Narrator and three recorded fixture sets start `yard_fight` by id. Converting the Mill for real means teaching the scripted Narrator to stand scenes and re-recording them. The proof (§8, PR 3) runs on a copy and touches none.

## 6. Exit rows

1. `pack:check` accepts the text yard and fails on a planted one for each check of §5 item 2: test, no model.
2. Ten openings of the text yard on terra: each stands four `goblin_warrior` and three `wolf` at the named places before the opening is told. A live run smaller than a fight.
3. Three fights of the text yard on terra: where a rolled check gave the party the ambush (or the bench set its flag) the goblins roll Initiative with Disadvantage, and where none did nobody does; a goblin left alone can give up by the engine's condition. A live run of one scene.
4. A fixture replays `place_creature` with `npc` and `start_fight` with terms and `on_end` on three ends: a surrender taken writes `snitt_yielded`; a surrender refused and fought out, and a win with no surrender, each write `yard_to_the_end`; never both. A first fight with one wolf writes nothing, and the yard's surrender after it still writes `snitt_yielded`. `on_end` with a flight is refused. Test, no model.
5. Zoya reads the text yard against the JSON yard: nothing the story needs is gone. A person.

Rows 2 and 3 gate the migration: if text cannot hold the yard, the 50 cards are not converted this way.

## 7. Holes, not decided here

1. **A hazard's damage** (the road snare in Mill Scene 2: a save, then 1d6). No Narrator command deals it. It waits for the Mill's own conversion, which the roadmap puts last.
2. **An outcome nobody wrote ahead, kept by the engine.** A sentence check's outcome lives in the Narrator's memory (§3.5). The engine-kept way for any outcome is the stake (decision 0083, `docs/design/stake-before-the-roll.md`), designed and parked.
3. **The sluice gate.** Raising it is the only setup for the Wendford mill cards' first line ("the mill wheel is turning again"), and nothing carries it there, on main or here. Zoya's board has it as owed.

## 8. PRs, after Stas accepts

1. `table:` the contract of §4 and the engine behind it. Row 4.
2. `table:` the text scene reader, the bare scene from the place record, the guard of §3.3 step 4, the Narrator's tools and its lines on standing a scene and on surprise, `pack:check`. Row 1.
3. `table:` the proof: a text copy of the Mill yard beside the original, played by `play:scene`, with a creature list for the two stat blocks the yard already uses. Rows 2, 3 and 5. The original, the scripted Narrator and the fixtures stay.
4. Then 0109's PRs in their order, on this format: the eight Wend scenes first (six are bare already), then the cards. The Mill converts last, as the roadmap has it.

## 9. Questions, answered

Stas, 2026-12-04 22:46Z, on all six: «Все да» (yes to each recommendation).

1. **Zoya's rule holds** (§3.5): a deed that an engine outcome decides is written by the engine, and the Narrator never says a deed happened. It goes into the bible as her amendment, in its own PR.
2. **Checks that only set a flag become sentences,** their outcome kept by the Narrator's `remember`. A typed check stays in the header only where a deed or coin hangs on it.
3. **The guard stays:** the opening is refused until every person of `here` stands. Counts of nameless creatures are the Narrator's reading.
4. **The Narrator names a side surprised,** held to a rolled check by its prompt and by Dina.
5. **The proof runs on the Mill yard** before any card is converted (§6, §8 PR 3).
6. **One file per scene,** with a header (§3.2).

## 10. The scope litmus

Five phrases at the yard, against a text scene:

| # | Phrase | Today | Text scene |
| --- | --- | --- | --- |
| 1 | «Обойду мельницу и нападу со спины» (I go round the mill and strike from behind) | surprise only if Scene 2's check set its flag; nothing done in the yard can earn it | **better**: a Stealth check, then the fight starts with the goblins surprised |
| 2 | «Беру последнего живым» (I take the last one alive) | the authored condition | **same**, by the terms sent at the fight's start; the engine writes `snitt_yielded` |
| 3 | «Сколько их?» (how many are there?) | from the scene file | **same, if placed**; row 2 measures it |
| 4 | «Кричу гоблинам: бросайте оружие, поговорим» (I shout to the goblins: drop your blades, let's talk) | talk, or the encounter as written | **better**: the Narrator may start no fight, or a fight with other terms |
| 5 | «Пусть один убежит и приведёт нас к остальным» (let one run and lead us to the rest) | refused: the yard's fight lists no flight | **same**: the yard's fight writes deeds, so it takes no flight (§3.5). In a scene whose fight writes none, flight is a term the Narrator may send |

2 of 5 better, 3 the same.

## 11. Read by

**Zoya** (the `zoya` agent; a continuity read of the first draft's text yard against the yard on main, the Wendford cards and 0109 §3), verdict:

> "The text yard keeps the yard's creatures and places but loses its debts. It drops the party's acceptance of the yield, the path where a yield is refused (which today writes `yard_to_the_end`), the rule that only one of the two deeds is written, Scene 2's `party_ambushes` and the sluice gate; and under §3.3 its `people: [snitt]` names Snitt before he yields. Letting the Narrator say a deed happened is worth its price for outcomes the engine cannot see, not for a fight's end the engine already rules, so as drafted the yard does not pass exit row 4."

What it changed in this draft:
- The party's acceptance, the sluice gate and "the fight is over with the party standing" are back: the text yard now keeps every line of today's prose (§3.2). The sluice gate's missing pay-off is hole 3.
- The refused surrender, one deed of the two, a forgotten or wrong deed: deeds went back to the engine (§3.5), `write_deed` and the worded `remembers` list are gone, and row 4 replays the three ends with no model.
- Snitt named before he yields: the header's people split into `here` and `later` (§3.3).
- `party_ambushes`: named in the text yard, and surprise rests on a roll (§3.4; §9, answer 4).
- 0109 §3 rules 7 and 11 (a free deed settling a drawn scene's question): gone with `write_deed`. Rule 8: `pack:check` on `here`. Rule 9: a decision's fight keeps its own terms (§3.4). Rule 10: checks that remember stay typed, and a drawn scene keeps its place's text (§3.6).
- Her proposed amendment to the bible was question 1; Stas took it (§9).

She has not read this second draft; row 5 is her read of the text yard as built.

**Copilot** (review of the second draft, three findings, all taken): the header's `on_end` was sent with the first fight of the scene, so one wolf killed early would have written `yard_to_the_end`; a flight would have written it over living goblins; and a drawn scene's generated file dropped its place scene's typed checks. §3.5, §3.6, §4, row 4 and phrase 5 of the litmus changed.

No player-facing line changes, so there is nothing for Vera to read until row 3's fights. Lev has not read this page.

## 12. Sources

Thread of 2026-12-04; `docs/design/cards-become-scenes-design.md` §3, §6, §7, §8, §15; `contract/protocol.md` §2, §4.3, §4.4, §4.10, §4.13; `scenarios/the_silent_mill/scenes/s3_mill_yard.json` and `prose/s3_mill_yard.md`; `worlds/wend/places/mill_yard.json`; `game/src/agents/dm.ts`; decisions 0035, 0083, 0109, 0112, 0114.
