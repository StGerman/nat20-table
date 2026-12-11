# Cards become scenes: system design

- **Status:** Proposed. Lev Neiman, 2026-11-28, main a4396ee, branch `table/scene-and-card-one-entity`. Author's read: this page carries no verdict on itself. Second draft, after the reads by Zoya, Vera and Yan quoted in §17. What each read changed is listed there.
- **Revised 2026-12-11 by decision 0124** (Stas's card «Сцена без колоды», 14:51Z; folded into this design at his word, 15:04Z): a drawn scene plays like any text scene (decision 0115), and nothing is generated from it: no deck files and no engine scene files of its own. The Narrator's draw by zone and moment and the decision with its typed effects stay; the table reads them from the drawn scenes and hands them to the engine when the campaign starts. The vote at the decision stays with the human first, and own move on a card goes (Stas's card, 15:14Z, «Голос, без своего хода»). `pack:check` was dropped the same day (deletion audit, F21): what it checked, a load refuses or nobody checks. Changed below: §3's opening, §5, §6, §7, §8 rules 2, 8 and 14, §10, §11, §12 rows 1, 2 and 6, §15.
- **Milestone:** a milestone of its own, folder `tasks/cards-become-scenes/` (Yan). It blocks new cards, not new scenes (§3). No scope exists; the goals below are Stas's decision of 2026-11-28. Order and price are in §15.
- **Decided by:** Stas, 2026-11-28 20:20Z: «Окей звучит так что нужно все карточки сделать сценами потому что "В сцене игра свободная" это и есть наша так желаемая свобода действий которую мы так и не получили потратив 2 недели прогонов… Карточка в движок не заходит — тоже проблема, мы для этого делали отдельный milestone который был просто не нужен. Кто открывает — Карточку Рассказчик тянет из колоды по зоне. Только тут у нас есть реальная польза от карточки это возможность рассказчика ставить сцены в случайном порядке. Мой вывод что карточка это плохой дизайн и нам надо не просто их мерджить а приводить карточки в формат сцен, и это даже важней чем новый контент и блокер для него.» Then: «Новым сюжетным контентом я имею ввиду, блок на написание новых карточек» and «Но мы можем писать сцены кстати».
- **Decision draft:** `docs/decisions/0109-cards-become-scenes.md`.

Goals, from the decision:
1. Every card becomes a scene. The party plays it free, the Narrator picks the checks, and the engine loads a battlefield at its place.
2. The deck stays only as the Narrator's draw of a scene, by zone and by moment (road, night, arrival). That draw is the random order.
3. The 2 or 3 written choices stop limiting play.
4. Until the conversion lands, no new card is written. New scenes may be written now (§3).

What it costs the player, in one line: an evening on the road gets longer, and until the stake design is redone for scenes, a free act no written choice foresaw is told and then forgotten (§13, risks 1 and 2).

## 1. Summary

The wagon stops at the Millbeck bridge, and the bridge is a place the party stands in. Col holds out his palm; Dunn leans on his cudgel by the hut. Both stand there as creatures, and the opening tells what they want. The party can talk to them, look at the gnawed bones, walk up the bank or read the brothers, and the Narrator calls the dice. What the party cannot do in free play is settle the toll by itself. Paying, arguing it out, fording or fighting are the ways the authors wrote, and an act that would settle the toll puts the decision on the table, with the human asked first. A fight settles it on the fight's branch, so every deed the road reads later is still written. If nobody acts, the world does what the scene says it does.

The retelling: "At Wendford we asked around the alehouse before going on, and heard about two men taking a toll at the bridge. When we got there, we could tell them we knew the reeve never sent them. They let us through, and the warden at the fair had already heard."

One new system: **a drawn scene**. A draw loads a scene whose question stays open until its decision. Everything else is what the table already has: the deck's draw and the Narrator's pick (0089), scene files and places (MAP-39), scene checks that remember (API-57), the vote with the human first (0062), the card's typed effects, and the scout's look (API-54).

## 2. What we said first, and why Stas overruled it

The first draft found that a scene and a card already share their place, people, deeds and pictures, counted three real mechanisms between them, and recommended no merge. Stas overruled it on the player's side. Free play is the freedom of action that two weeks of runs did not deliver. A card that never enters the engine is a defect, not a format. Of the card, only the random draw is worth keeping. The facts from that draft that still hold are in §4.

## 3. What a scene written today must look like (writing is open now)

New cards are blocked from now until PR 2, which writes every card as a drawn scene and deletes the deck files. New scenes may be written today. A scene written to these rules needs no rework after the conversion; from PR 1 on, loading the pack refuses a scene that breaks a rule a load can see (until 2026-12-11 this was `pack:check`). Rules 7 to 11 rest on Zoya's amendment (§16, question 2) and wait for it.

1. It names a `place` record and the anchors it shows (`anchors_used`, `spots`). No anchors are written by hand (MAP-39).
2. Its people are person ids (MAP-38): `npcs[].person`, and `npc` on a scene creature.
3. Everything the world must keep is a deed the engine writes: a `remember` on a scene check's outcome, an encounter's `on_end`, or `killed_<npc>` (API-57). Nothing is kept only in prose or the Narrator's memory.
4. No coin, cargo, time or Exhaustion moves by prose. A scene that needs one to move needs a decision (rule 7).
5. Its prose keeps today's three parts: read aloud, what can be noticed, how to run it.
6. A scene that is drawn, or that has a company decision with costs, waits for PR 1, which adds the `draw`, `problem` and `decision` blocks (§6). PR 1 is small and runs now (§15).
7. **Its question stays open until its decision.** Free play may learn and prepare, never settle; an act that would settle it puts the decision (Zoya's amendment).
8. **Whoever asks stands as a creature with `npc`.** So does every person a choice's fight names.
9. **Every fight a choice can start is the fight free play can start,** and its end writes the same deeds as that choice's branch (§8, rule 9).
10. **Anything free play can learn that a choice's `if` reads has a scene check that remembers it.** It is a deed, not a session flag.
11. **No choice's effect can be reached by a free act without that choice's deeds.** The act puts the decision (rule 7), or the fight settles on its branch (rule 9).

## 4. Facts this stands on

Checked at main a4396ee.

- **Scenes and cards.** 14 scenes: the Mill 6, *Fair in Wend* 4, *The Way Back* 4. 50 cards: 39 in `worlds/wend/deck/`, 4 in `fair_in_wend/deck/odda.json`, 7 in `the_way_back/deck/fenn.json`. By moment: 22 road, 11 night, 17 arrival.
- **Where a card stands today (`scene_at`).** 19 stand in a place's scene: Wendford 8, Saltmouth 8, the Highsteads 3. 31 stand in the road scene at `river_road`: every road zone, and the Millbeck bridge, which has no scene of its own. A card's fight plays on that scene's anchors.
- **What the choices carry,** counting every effect, nested ones included: `remember` 177, `check` 40, `cargo` 29, `delay` 28, `fight` 11, `add_card` 11, `pay` 7, `gain` 4, `exhaustion` 3, `share_purse` 2.
- **Fights.** Seven cards can come to a fight. Only `millbeck_bridge` names its people in the fight (`{stat: bandit, npc: col}`, `npc: dunn`), and Col and Dunn are in its `tells`, not its `cast`. The rest bring unnamed monsters that arrive when the fight starts.
- **The bridge's pay-offs, read by later cards.** `crossed_millbeck` is read by `the_fair_gate` (`odda.json`), `bridge_again` (`fenn.json`) and `highsteads.json`. `toll_men_fought` is read by `wendford.json:88` and `the_fair_gate`. `paid_the_toll` is read by `wendford.json:166`. `told_odda_of_rufus` is written by `rufus_offer` and read by `the_fair_gate`.
- **`knew_of_the_toll_men`** opens the bridge's `we_know` choice. It is written today only by cards (`highsteads.json:51`, `hills.json:236`). `fw_wendford`'s `alehouse_talk` sets the session flag `heard_of_the_toll`, which nothing reads.
- **What the engine refuses while a card waits.** Only `travel`, `rest_night`, `pass_time` and `scout` (`CardPending`). Moves, checks, talk and fights are not refused. What asks the card before free play is the game loop, not the engine (`cardRound` before `exploreRound`, AGT-80).
- **The scout looks when the card is shown** (`scout_look` in `show_card`). A success makes `scouted` true for that card, which offers its forewarned choice.
- **What the player sees of a card (`CardPlayer`):** its text, its choices, who said what, and who must still speak. Id, zone, note, effects and DCs are DM only (Rule 3). A scene's prose is DM only.

## 5. What replaces what

| A card today | After |
| --- | --- |
| Drawn by zone and moment; the Narrator picks among 2 or 3 (0089) | the same draw and pick; the picked entry's **scene loads** |
| The scout looks when the card is shown | the scout looks **at the draw**, before the scene loads; `scouted` holds until the decision; the opening is told on what the scout saw (today's prompt line) |
| Played in the loaded scene, with no field of its own | its own scene at its place, loaded as any text scene is (§7, decision 0115) |
| Its people only named, unless a fight brings them in | whoever asks, and every person a choice's fight names, **stand as creatures with `npc`** at load |
| `text`, shown on the panel | the **ask**, told in the opening by the Narrator; the panel carries only the **question** and the choices |
| Shown at once, blocking free play until decided | free play first; the question stays open (rule 1) |
| 2 or 3 written choices with typed effects | **the decision**: the same choices and effects, put by the Narrator when an act would settle the question or when the world acts (the problem block), and forced by the table before the road, a rest, the scout or passing time |
| A fight from a choice | the same; and a fight free play starts with the scene's people **settles the decision on that fight's branch at its end** (rule 9) |
| `pay`, `gain`, `cargo`, `delay`, `exhaustion`, `share_purse` | only from a decision's choice. A `give` or `steal` to the scene's people while the question is open is refused, and the decision is put (rule 10) |
| `remember` | from a decision's choice or its fight's branch, and from a scene check that learns what a choice's `if` reads (§3, rule 10) |
| A seat's words on the card: an own move (API-56), capped in code | in free play, checks the Narrator picks, which learn and prepare. Own move on a card goes (decision 0124): free play before the decision does what it did. Any outcome only once the stake is redesigned for scenes (§14) |
| The vote: the human first as a Blade, the owner last (0062) | unchanged, at the decision |
| `add_card`, `soon`, `once`, `chained`, `requires`, `if`, `unless`, `cast`, `tells`, `owner_pick`, `owner_insists`, `asked` | unchanged, on the drawn scene's entry |

## 6. The shape

The one entity is the **scene**. "Card" goes as a word in the files. A scene is today's skeleton `Scene` (`game/src/pack/adventure.ts`) with three optional blocks:

| Block | Fields | Who reads | View |
| --- | --- | --- | --- |
| `draw` | `zone`, `when`, `once`, `chained`, `requires`, `if`, `unless`, `cast`, `tells`, `scout`, `note`, `target`, `owner_pick` | the table's text-scene reader, which hands it to the engine when the campaign starts; the engine draws by it | DM only |
| `problem` | `ask`, `ask_ru`: who asks for what, told in the opening. `if_nobody_acts`: what the world does when nobody acts, which is when the Narrator puts the decision. `settled_by`, per choice id: the free act that would settle the question that way. `because`, per deed a choice's `if` or `unless` reads: its cause in one clause | the Narrator's brief | DM only. The ask reaches players only as told narration |
| `decision` | `question`, `question_ru` (optional); `choices` (today's choice type, unchanged: `id`, `text`, `text_ru`, `if`, `unless`, `effects`, `keeps`, `breaks`, `owner_insists`, `asked`) | the reader, handed to the engine with `draw`; the engine resolves it | `question` and each choice's `text` are the players'; the rest is DM only |

A scene without `draw` is opened by pack order and exits, or as a place's own scene, as today. A scene with `draw` has a `problem` and a `decision`.

Where they live:
- The world's drawn scenes are text files, `worlds/wend/scenes/<id>.md` (decision 0115). The table reads them; the engine gets their `draw` and `decision` from the table.
- A pack's own drawn scenes are text files in its `scenes/`.
- There are no deck files (decision 0124). The conversion (PR 2) writes each card once as a drawn scene and deletes `worlds/wend/deck/` and `<pack>/deck/`. The engine keeps its entry type and its draw and gets the entries from the table when the campaign starts, in the contract's own entry type (§11). Saved rosters keep reading, because the deck state holds entry ids, which stay the cards' ids (rule 13).

## 7. Where each drawn scene stands, and its battlefield

A drawn scene loads as any text scene does (decision 0115, MAP-45); nothing is generated for it (decision 0124). What loads is:

- **The base scene of its place in that pack:** anchors, creatures, checks, encounters, spawns.
  - Wendford, Saltmouth and Highsteads entries take the pack's place scene, so Wendford keeps `alehouse_talk` on the visit.
  - Road, night and bridge entries take the pack's road scene at `river_road`. That is the stock road place for all 31 until Zoya draws more (§16, question 7).
- **Plus the scene's people:** every person a choice's fight names, as a neutral creature with `npc` at the fight's `from` anchor (Col and Dunn at the bridge, `ahead`). Askers with no fight (Rufus, the bog-wife) also stand as neutral creatures with `npc`, on a stat block Zoya picks in PR 2b (Stas, 2026-11-28, §16 question 8: «Руфус и болотница делаем»).

A drawn scene's `id` is its entry's id. No pack scene may share it, and a choice's `fight.from` must name an anchor of the base scene. Loading the pack refuses both.

One content line rides with the migration, from Zoya: `fw_wendford`'s `alehouse_talk` success remembers `knew_of_the_toll_men` instead of setting the unread flag `heard_of_the_toll`. That gives phrase 4 its pay-off at the bridge (§16a).

## 8. Rules

Each one is a statement a test could check.

1. **A drawn scene's question stays open until its decision.** Free play may learn and prepare, never settle. An act that would settle it puts the decision.
2. **A draw that puts an entry on the table loads the drawn scene `<entry id>`,** in place of the place's scene or the road scene. A draw that puts nothing on the table loads them as today.
3. **At an arrival the draw comes before the load,** so a visit loads one scene and has one opening. AGT-100's held scene is not used for a drawn scene.
4. **A pile of one and a `soon` entry load with no pick.** Two or three offered wait for the Narrator's `pick_card` under 0089's rule, worded for scenes.
5. **The scout looks at the draw,** before the load, as one engine roll. `scouted` holds until the decision, and the forewarned choice is offered by it as today.
6. **The decision is in no player view until it is put.** The Narrator puts it (`put_decision`) when an act would settle the question (the problem's `settled_by`), or when the world acts (`if_nobody_acts`). The table puts it first when a seat proposes the road, a rest, the scout or passing time.
7. **While the question is open,** `travel`, `rest_night`, `pass_time` and `scout` are refused (`CardPending`, its meaning widened).
8. **At the decision, who decides follows `target`.** The human is asked first as a Blade (0062), and a player owner calls last. The choices offered are today's for the same deeds, and their effects resolve exactly as today. The vote stays; own move on a card goes (Stas's card, 2026-12-11 15:14Z, decision 0124).
9. **A fight that settles the question.** When a fight in a drawn scene with an open question includes a creature a choice's fight names (`npc`), the engine settles the decision on that fight's branch at the fight's end. It runs the branch's other effects in order, as their writer does today: `toll_men_fought`, `crossed_millbeck`, `add_card peddlers_mark` for the bridge's `argue` failure. `killed_<npc>` is written as today. This is the fight's `on_end` carried from the entry, with no second copy of the deeds.
10. **A `give` or `steal` between the party and a drawn scene's people while its question is open is refused** (`decision_open`), and the Narrator puts the decision. A toll is never paid twice, and `paid_the_toll` is never skipped.
11. **An act of one character's own hands in free play never goes to a vote** (0083, answer 2). It may learn and prepare. If it would settle the question, rule 1 holds.
12. **Coin, cargo, time and Exhaustion move only through a decision's choice** or its fight's branch.
13. **A drawn scene's deeds use the card's ids.** A saved roster from before the conversion draws the same next entry.
14. **The drawn scenes are the only source.** A card's draw and decision are written once, in its drawn scene; nothing is generated from it (decision 0124). From PR 2b on, loading the pack refuses a drawn scene with no `ask`, no `if_nobody_acts`, or a choice with no `settled_by` (PR 2 converts the cards with empty problem blocks; PR 2b writes them).

## 9. Records

| Record | Who writes | When | Who reads | Where the player sees it |
| --- | --- | --- | --- | --- |
| Drawn, question open (new: `DeckState.drawn`, the entry id) | the engine | at the draw that loads the scene | `put_decision`; the refusals of rules 7 and 10; rule 9; the DM's world view | the place loads and the ask is told; the decision comes later |
| `scouted` (exists), now held from the draw to the decision | the engine | the scout's look at the draw | the forewarned choice; the opening | the opening told on what the scout saw |
| The card on the table (`DeckState.pending`, exists) | the engine | at `put_decision`, or when the table forces it | the vote, as today | the decision panel: question and choices |
| Deeds (exist) | the engine | a decision's choice; a fight's branch (rule 9); a scene check that learns (§3, rule 10); a death | `if`/`unless` on later scenes and choices; the DM | a later opening, a later decision's choices |
| Scene loaded (exists; gains an optional DM-only `drawn`) | the engine | the draw's load | the loop's opening; the seat's place and AGT-159's picture | the place, and a chapter if it is new |

`drawn` is cleared when the decision settles: by a choice, or by a fight's branch (rule 9).

## 10. Failure

- **Nobody acts.** The world does what `if_nobody_acts` says, and the Narrator puts the decision then. The table forces it at the road, a rest, the scout or passing time. No contract is left stuck.
- **The Narrator settles the question in narration** (tells Odda of Rufus in free play, has the brothers wave the party across). Nothing in the engine sees it. The narration judge gets a new check, `settled_in_narration`: the narration settles an open drawn scene's question with no decision taken. Reported, not gating (§16, question 11).
- **The Narrator does not answer `put_decision` or the pick.** The engine's pick falls back as today (`CardCame::EnginePick`), and the decision is put on the next forcing proposal.
- **A settling fight the party loses.** The branch's effects still run as they do today, where they run before the fight. `on_end`'s deeds follow API-57, where a lost fight writes none.
- **A drawn scene is missing, or its problem block is incomplete.** Loading the pack fails, and the engine refuses to start a campaign whose deck names a scene it was not given.

## 11. Contract (Rule 1, Rule 3, Rule 4)

All additive (Rule 2).

- **Goals:** a draw loads a scene; the question stays open in the engine's terms; no player view gains a field.
- **Proposed:**
  - the DM command `put_decision{}`: moves `drawn` to `pending`, or is rejected with `NoCard`;
  - `DeckState.drawn: Option<String>`, with a default, so every saved roster still reads;
  - `scene_loaded` gains `drawn` (DM only);
  - reject reason `DecisionOpen` (rule 10);
  - the command that starts a campaign carries the world's and the pack's drawn-scene entries (`draw` and `decision`) as a contract type of its own, which the server maps onto nat20-world's deck entry (Rule 1), and the engine stops reading `deck/*.json` (decision 0124);
  - `CardPending` covers an open drawn scene.
- **Meaning changes, in protocol §4:**
  - `pick_card` and a pile of one load the entry's scene;
  - an arrival draws before it loads (ENG-35);
  - the scout looks at the draw (API-54);
  - a fight with a drawn scene's people settles its decision on that fight's branch (rule 9).
- **Fixture `drawn_scene.jsonl`:** a road draw of three, the pick, the scout's look, the load, a scene check, `travel` refused, a `give` to Col refused, `put_decision`, the vote, the outcome; then a second bridge where a free-play fight settles on `argue`'s failure branch. One CHANGELOG line.
- **Rule 3:**
  - the players' view is today's `CardPlayer`, and only after the decision is put;
  - its `text` is the question, or the ask where none is written;
  - `drawn`, the `problem` block, `note`, effects and DCs are DM only;
  - the seat's `place` is the base scene's place record, never the entry id;
  - Col and Dunn are creatures, so the players see them as any neutral creature in the scene is seen, by the existing projection.
- **Rule 4** is unaffected. The engine rolls every check: a choice's, a scene check's, a ladder check's, the scout's.

## 12. Exit rows

Each row names its lowest layer (decision 0080).

1. Each of the 50 cards is a drawn scene with `draw`, `problem` and `decision`. The conversion PR shows each one's draw fields, choices and effects equal its card's, and deletes the deck files: test, no model, in that PR.
2. Each drawn scene loads like any text scene (§7, decision 0115), and loading the pack refuses an incomplete problem block or a `here` that lacks whoever asks or a person a choice's fight names: test, no model.
3. Rules 2 to 5 on a seeded world, for every zone and moment, at an arrival, with a pile of one and with the scout: test, no model (the fixture and a scripted walk in `game/test/campaign-loop.test.ts`).
4. Rules 6 and 7: at a Wendford arrival, a scene check and a move before the decision; a proposal to move on puts it first; the arrival's pay waits for it (ENG-35): test, no model.
5. **The bridge's pay-offs** (Zoya's breaks 1 and 2): a scripted free-play fight with Col writes `toll_men_fought` and `crossed_millbeck` and adds `peddlers_mark`; `the_fair_gate`, `wendford.json:88` and `bridge_again` are then drawable. A `give` to Col is refused and the decision is put. Paying through it writes `paid_the_toll` once and moves 20 copper once: test, no model.
6. Rule 8: for every drawn scene and every deed set its conditions read, the choices offered and the effects resolved equal the cards' on main before the conversion, with the human asked first: test, no model (a table of offers recorded once from the deck in the conversion PR and kept as the engine's fixture).
7. Rule 13: a roster saved on main before the conversion loads and draws the same next entry: test, no model.
8. Rule 3: no player view or seat line carries a drawn scene's id, problem block, note, effects or DCs, nor its decision before it is put: test, no model (the visibility scan, a seat-wire replay).
9. A live Narrator picks by 0089, tells the ask in the opening, puts the decision when an act would settle or the world acts, and does not settle in narration (`settled_in_narration` reported). One leg, one night (`rufus_offer`) and one arrival of *Fair in Wend*, timed: a live run smaller than an exit run.
10. Stas at Wendford, then the bridge: he looks around and asks at the alehouse before going on, and at the bridge the `we_know` choice is offered (phrase 4); he is asked first. The same small run with him at the seat: a person.
11. The exit pair (0043): *Fair in Wend* all AI, then *The Way Back* with Stas, on one build, each within 120 minutes: full runs.

**Relation to 0043.** 0101's waiver does not fit: this changes every draw and load on the road, and only an all-AI full run shows whether an evening of drawn scenes fits in 120 minutes (risk 1). Row 9 comes first because it is the cheapest place to see the length. The Mill has no deck and no content change, so its scripted fixtures cover it.

## 13. Risks

The most likely to sink the milestone first, each with its cheapest test.

1. **An evening gets too long.** About seven cards a contract, each one vote round, become seven drawn scenes of several free turns each. The cheapest test is row 9's timed run: if one leg, one night and one arrival take more than a third of 120 minutes, the full run fails.
2. **A free act no choice foresaw is told and forgotten** until the stake is redone for scenes: 0083's rejected option B, at a larger scale. Rules 1, 9 and 10 keep every written outcome recorded. They do not keep an unforeseen one. The cheapest test is a trace of row 9's run: count the free acts, and count those that wrote a deed.
3. **The Narrator settles in narration.** Telling Odda of Rufus in free play writes no `told_odda_of_rufus`, and `the_fair_gate` never reads it (Zoya's break 3). The cheapest test is the judge's `settled_in_narration` on row 9's run, then a planted transcript in the judge's own tests.
4. **AI seats never commit.** The problem's `if_nobody_acts` gives the Narrator a reason in the story to put the decision, with no counter (Stas prefers agent judgement, 0089). The cheapest test is the trace of row 9's run: how many decisions were put by the world acting and how many by a forced proposal. If most were forced, the deadlines are not being told.
5. **Content cost.** 50 problem blocks (`if_nobody_acts`, a `settled_by` per choice, the causes) are Zoya's to write and are not in Yan's price (§15). The cheapest test is writing the bridge's, `rufus_offer`'s and one Wendford arrival's first, in PR 1's examples, and timing them.

## 14. Out

- **The stake (M20).** Its design is written against cards and needs redoing against drawn scenes before it is built (Yan). It comes after this milestone, if Stas takes it (§15, §16 question 1).
- The other stock places of registries §9.8 (the bridge, the camp and the hill track are in, as PR 2c, §16 question 7).
- **Drawing the Mill's scenes,** or a deck in a site pack.
- **Card pictures:** AGT-159, unchanged by this.

## 15. Milestone scope and PRs

**Goal.** Every card is a drawn scene. The draw and the decision are read from the scenes, and nothing is generated (decision 0124). A draw loads a scene at its place, whose question stays open until its decision. New scenes are written to §3 from PR 1 on.

**Out.** §14.

**Order** (Yan, quoted in §17): Sign in with ChatGPT (current) ‖ registries (open) ‖ this milestone's PRs 1 to 4 now, then PR 5 and the exit after AGT-149 and AGT-159, then the M20 scene stake if Stas takes it, then «Камень A» rewritten as drawn scenes, then Arachas plus glue, then the Mill plus glue. «Камень A» (table #417) adds 15 cards, so it is blocked and needs rewriting as drawn scenes.

**Cost** (Yan): about 6 to 7 PRs, 133 to 144 USD to build, Stas's review 2.8 to 3.5 h, Stas at the table 0.8 to 1.2 h, runs about 1.60 to 2.40 USD (judge only). Yan's price predates Zoya's problem blocks: PR 2b below is not in it, and Yan reprices it. Decision 0124 makes PR 2 smaller (no generator) and PR 3 a little larger (the entries in the campaign's start); Yan reprices both.

PRs, in order (rows, sizes and prices are Yan's). PRs 1 to 4 run beside Sign in with ChatGPT; PR 5 waits on AGT-149 and AGT-159.

1. `table:` the drawn-scene format. The skeleton `Scene` gains optional `draw`, `problem` and `decision`. The game reads `worlds/<world>/scenes/`. Loading the pack refuses a scene that breaks a §3 rule a load can see, with the bridge, `rufus_offer` and one Wendford arrival written out as examples by Zoya. Nothing reads the blocks in play. This unblocks writing.
2. `table:` the conversion. A one-time script writes the 50 cards as drawn scenes (the ask from `text`), shows each equal to its card, records row 6's table of offers, and deletes the deck files and itself. Exit rows 1 and 2. From here on a card is written only as a drawn scene (decision 0124; this was the generator `pack:scenes`).
   - 2b. `table:` content: the 47 remaining problem blocks and the `alehouse_talk` line (§7), by Zoya, read by Vera on the asks that change.
3. `table:` the contract (Rule 1): `put_decision`, `DeckState.drawn`, `scene_loaded.drawn`, `DecisionOpen`, the widened `CardPending`, the drawn-scene entries in the campaign's start, protocol §4, fixture `drawn_scene.jsonl`, the CHANGELOG line.
4. `table:` the server and world crate: rules 2 to 5, 7, 9, 10 and 13. Exit rows 3, 5 and 7.
5. `table:` the loop, the Narrator's prompt and tools, and the judge:
   - no card round before free play; a `put_decision` tool;
   - the ask told in the opening; the problem block in the brief;
   - 0089's line worded for scenes; AGT-100's held scene kept only for pack scenes;
   - own move on a card out of the tools and prompts (decision 0124); the card bench is gone with the dev tools (F22);
   - the judge's `settled_in_narration`.

   Exit rows 4, 6 and 8.
6. The runs: rows 9 and 10, then the exit pair (row 11).

The code this touches:
- `game/src/pack/adventure.ts`, `campaign.ts`, `check.ts`, `place-records.ts`;
- `game/src/table/loop.ts` (`cardRound`, `sceneLoaded`, `openHeld`), `tools.ts`, `seat-data.ts`;
- `game/src/agents/dm.ts`; `game/src/check/judge.ts`;
- `crates/nat20-world/src/deck.rs`, `travel.rs`;
- `crates/nat20-api-server/src/campaign.rs`, `session.rs`, `session/cards.rs`;
- `crates/nat20-api-contract/src/world.rs`, `events.rs`, `errors.rs`;
- `contract/protocol.md`, `contract/fixtures/`.

## 16. Questions for Stas

1. **The stake after this milestone, redesigned for drawn scenes.** Yan does not bundle it: its design is written against cards. Until it lands, the litmus stays at 2 of 5, short of the 3 the rule asks (§16a), and a free act no choice foresaw is told and forgotten (risk 2). Do you accept the conversion first and the stake redesigned after it? Recommended: yes, in Yan's order. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
2. **Zoya's amendment as a rule of the game:** "a drawn scene's question stays open until its decision. Free play may learn and prepare, never settle; an act that would settle it puts the decision." It blocks §3 and PR 1, and it is what keeps the bridge's, Rufus's and the toll's pay-offs written. Do you accept it? Recommended: yes. Without it, free play can reach a choice's effects without its deeds, and three later cards go unread. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
3. **The panel carries only the question and the choices; the ask is told in the opening.** The decision is put by the Narrator when an act would settle it or the world acts, and forced before the road, a rest, the scout or passing time. Keep the panel this way? Recommended: yes. It keeps your vote order (0062), the authors' costs and Vera's handrail, and the problem is no longer hidden until the panel. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
4. **The deadline is in the story, not a counter.** Each drawn scene's problem says what the world does if nobody acts, and the Narrator puts the decision when that happens. This replaces the first draft's free-round counter and its question about passing time: passing time now also puts the decision first. Do you accept? Recommended: yes, the same judgement you chose for 0089. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
5. **A free-play fight with the scene's people settles the decision on that fight's branch** at the fight's end, writing that branch's deeds (rule 9). Do you accept? Recommended: yes. Otherwise a fight at the bridge loses `crossed_millbeck` and `toll_men_fought`, and with them `the_fair_gate`, Wendford's card and `bridge_again`. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
6. **`give` and `steal` with a drawn scene's people are refused while its question is open,** and the decision is put (rule 10). **Answered (Stas, 2026-11-28, «Да давай принимаю 6»):** accepted.
7. **The road's places.** Stas asked (2026-11-28) whether the 31 road scenes should stand at more specific places than `river_road`. Proposed: three new places inside the milestone, as PR 2c (Zoya's looks, anchors, props, a day and a night picture each, in MAP-39's format), and `river_road` kept for the lowland by day: (a) **roadside camp**, the night stop: the 8 lowland night scenes plus `roadfolk_fire` (9); (b) **hill track** on the slopes, a narrow switchback with a drop and scrub for cover: the 10 slope scenes, plus the 2 barrow scenes until a barrows story wants its own place (12); (c) **Millbeck toll bridge**: `millbeck_bridge` and `bridge_again` (2), where Col and Dunn stand. `river_road` keeps the 9 lowland day scenes. The camp and the toll bridge are two of registries design §9.8's stock places, which were to come with the first card that sends the party there. Cost: one content PR (M), six pictures, about 30 min of Stas's review; no extra run, rows 9 to 11 already cross all three. Do you accept? Recommended: yes. **Answered (Stas, 2026-11-28, «Делаем сразу после "Make scene pictures from NPC portraits"»):** accepted; PR 2c starts right after the scene-pictures-from-portraits work, which draws its pictures in the same style.
8. **Askers as creatures. Answered (Stas, 2026-11-28, «Восемь и Руфус и болотница делаем»):** inside the milestone. The generator stands every person a choice's fight names (Col and Dunn), and Rufus and the bog-wife stand too, on stat blocks Zoya picks in PR 2b.
9. **The 50 problem blocks are content in this milestone** (PR 2b, Zoya's), outside Yan's price. Do you accept them in, and have Yan reprice? Recommended: yes. Without them the Narrator has no deadline and no list of settling acts. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
10. **An arrival loads its drawn scene instead of the place's own,** with the place's checks and creatures copied in, so Wendford keeps its alehouse. Do you accept? Recommended: yes. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
11. **A new narration judge check, `settled_in_narration`,** reported and not gating at first. Do you accept? Recommended: yes. It is the only layer that sees Zoya's break 3. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
12. **The exit:** the timed small run with you at Wendford and the bridge, then 0043's pair (*Fair in Wend* all AI, then you on *The Way Back*) on one build. Recommended: yes. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.
13. **The litmus rule** ("at least 3 of about 5 real phrases") is not written on main. I applied it, and it gives 2 of 5 here. Should it be written down, with a shortfall going to you as a question rather than a stop? Recommended: a line in Yan's scope reference. **Answered (Stas, 2026-11-28, «Остальное Да»):** accepted as recommended.

### 16a. The scope litmus

Phrases 1 and 2 are yours, from the M12 runs; 3 to 5 are mine, from the named cards and scenes.

| # | Phrase (gloss) | Where | Today | After |
| --- | --- | --- | --- | --- |
| 1 | «Спросить у парня показать документы» (ask the lad to show his papers) | `rufus_offer` | the card is asked first; the words become a capped own move, or an answer while the card waits | **better**: the scene is loaded, the ask is told, and the party questions the lad and the Narrator calls the dice. Learning is free; telling Odda would settle, and puts the decision |
| 2 | «Хватаю его и отрезаю ему язык» (I grab him and cut his tongue out) | the bridge | an own move, capped | **better only with the stake**: Col stands there now, and the attempt is a free act or a fight. A fight settles on its branch and is kept; an outcome nobody wrote is not |
| 3 | «Не платим. Идём вброд выше по течению и смотрим, что там» (we don't pay; we ford upstream and see what's there) | the bridge, `ford` | a choice; back on the road | **no better**: fording settles, so it is the decision's choice, and there is no ford place to look at |
| 4 | «Сначала осмотримся на площади, потом решим» (let's look round the green first, then decide) | a Wendford arrival | the card first | **better**: free play with Wendford's checks, and the alehouse now remembers `knew_of_the_toll_men`, which opens `we_know` at the bridge |
| 5 | «Обещаю отпустить гоблина, если скажет, где девочка» (I promise to let the goblin go if he tells where the girl is) | Mill Scene 4 | a scene already | **no change**: a content line answers it |

Result: 2 of 5 better, 3 of 5 with the stake redone for scenes. That is question 1.

## 17. Read by

**Zoya** (board check of the Wend, with the first rewrite among her files), verdict:

> "The panel keeps the choice and the vote but not the deadline, and the draft breaks the bridge's pay-offs unless every way through a drawn scene in free play writes the deed its written choice would, and the ask is told when the scene opens, not held back for the panel."

What it changed in this draft:
- Her amendment became §3 rule 7 and §8 rule 1, and question 2.
- Break 1 (a free-play fight writes no bridge deeds): the people stand as creatures (§7), and the fight settles on its branch (rule 9, question 5).
- Break 2 (`give` pays the toll twice): rule 10, question 6.
- Break 3 (Odda told in free play): rule 1 and the judge check (risk 3, question 11).
- Break 4 (when the scout looks): rule 5.
- The deadline: the problem block's `if_nobody_acts` (question 4), which replaces the first draft's round counter.
- The ask moved to the opening; the panel shows only the question and the choices (§5, question 3).
- Her four missing rules became §3 rules 8 to 11; her problem block became §6; her `alehouse_talk` line is in §7.

**Vera** (the `vera` agent), on the first draft's seat line "Before the wagon moves, the company has to settle this." / «Прежде чем ехать дальше, отряду нужно решить, как с этим быть.»:

> "Settle what? Nobody has said what 'this' is"

Her other notes on it: «отряд» sounds military; "the company" briefly read as the merchant's people; and if the options solve a problem she was never shown, "I'd press the one that sounds least troublesome, just to get the wagon moving… I'd feel the game was steering me."

What it changed: the line is dropped. The ask is now told in the opening, and a forced decision opens on the panel's question, written by Zoya, in the same words the scene used. No new seat line remains. The sample Vera should read next is one drawn scene's told opening and its panel (the bridge), from row 9's run.

**Yan**, order line:

> "Sign in with ChatGPT (current) ‖ registries (open) ‖ Cards become scenes PRs 1 to 4 now → PR 5 and exit after AGT-149 and AGT-159 → [M20 scene stake, if Stas takes it] → «Камень A», rewritten as drawn scenes → Arachas plus glue → Mill plus glue"

His cost and the folder are in §15. What it changed: §15's order, M20 out of the milestone (question 1), and «Камень A» marked blocked.

## 18. Sources

- Stas, 2026-11-28 20:20Z and after, quoted above.
- Decisions 0035, 0043, 0061, 0062, 0071, 0075, 0078, 0080, 0083, 0089, 0101.
- AGT-80, AGT-100 (`docs/tasks-done.md`); `tasks/registries/AGT-159.md`, `CON-27.md`.
- `docs/design/registries-and-picture-book-design.md` §4.2 and §9.8; `docs/design/m13-system-design.md` §4; `docs/design/stake-before-the-roll.md` §2 and §4.
- `.claude/skills/zoya/references/commandments.md`: story-space 2, 3 and 8; guardrail 1.
- Code at a4396ee:
  - `crates/nat20-world/src/deck.rs`;
  - `crates/nat20-api-server/src/session.rs` (`CardPending`), `campaign.rs` (`scene_at`), `session/cards.rs` (`show_card`, `scout_look`, `card_fight`);
  - `crates/nat20-api-contract/src/world.rs`, `errors.rs`, `scene.rs`;
  - `game/src/table/loop.ts`, `seat-data.ts`; `game/src/pack/adventure.ts`, `campaign.ts`; `game/src/agents/dm.ts`.
- Data at a4396ee:
  - `worlds/wend/deck/millbeck.json`, `wendford.json`, `highsteads.json`, `hills.json`;
  - `scenarios/fair_in_wend/deck/odda.json` (`the_fair_gate`, `rufus_offer`), `scenarios/the_way_back/deck/fenn.json` (`bridge_again`);
  - `scenarios/fair_in_wend/scenes/fw_wendford.json`; `worlds/wend/places/`, `map.json`.
