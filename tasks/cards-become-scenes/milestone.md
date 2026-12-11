---
type: Milestone
title: "Cards become scenes"
description: "Every card is a drawn scene: no deck file is left, only the Narrator's draw by zone and moment, read from the scenes; a draw loads a scene at its place with its people standing in it, played free until its question is decided; no number until Stas gives one"
state: open
---

# Goal

The wagon stops at the Millbeck bridge and the bridge is a place the party stands in: Col and Dunn stand there, the opening tells what they want, the party talks, looks and reads them while the Narrator calls the dice, and the written choices come only when an act would settle the toll, the world acts, or the party moves on (Stas, 2026-11-28 20:20Z: «В сцене игра свободная»; «Карточка в движок не заходит — тоже проблема»).

- Every one of the 50 cards becomes a scene with `draw`, `problem` and `decision` blocks; the deck files are deleted, and nothing is generated from the scenes (decision 0124).
- At the decision the party votes as today, the human first (0062); own move on a card goes (Stas's card, 2026-12-11 15:14Z).
- A drawn scene's question stays open until its decision (Zoya's amendment, accepted by Stas, design §16 question 2).
- Whoever asks stands as a creature with `npc`: Col and Dunn by the fight they are named in, Rufus and the bog-wife on stat blocks Zoya picks (question 8).
- The road scenes stand at three new places besides `river_road`: the roadside camp, the hill track and the Millbeck toll bridge (question 7).
- New cards are blocked until MAP-42; new scenes may be written to design §3 from MAP-41 on.

Design: `docs/design/cards-become-scenes-design.md` (Proposed), decision `docs/decisions/0109-cards-become-scenes.md` (accepted with table #536), superseded in part by `docs/decisions/0124-drawn-scenes-without-a-deck.md` (table #692). Stas answered all 13 of the design's §16 questions on 2026-11-28.

# Out

- The stake (M20): its design is written against cards and is redone for drawn scenes after this milestone, if Stas takes it (question 1).
- «Камень A» (table #417, scope and design, no task files on main): waits for this milestone, and its 15 cards are rewritten as drawn scenes before its rows are written.
- The other stock places of registries design §9.8 (ford, crossroads, farmyard, inn yard, forest clearing, roadside ruins); a barrows place, until a barrows story wants one.
- Drawing the Mill's scenes, or a deck in a site pack.
- Card pictures: none; decision 0117 (2026-12-05) moves the bridge and fire paintings to MAP-44's places.

# Exit criterion

Each row names its lowest layer (decision 0080). Rows 1 to 11 are the design's §12; row 12 comes from Stas's answer to question 7.

1. Each of the 50 cards is a drawn scene with `draw`, `problem` and `decision`. The conversion PR shows each one's draw fields, choices and effects equal its card's, and deletes the deck files: test, no model, in that PR (decision 0124; before 2026-12-11 the deck files were regenerated and compared byte for byte).
2. Each drawn scene loads like any text scene: the bare scene of its place with its typed checks (text scenes design §3.6, decision 0115), and loading the pack refuses an incomplete problem text, or a `here` that lacks whoever asks or a person a choice's fight names: test, no model (decision 0124: no generated file; `pack:check` was dropped, F21).
3. Rules 2 to 5 on a seeded world, for every zone and moment, at an arrival, with a pile of one and with the scout: test, no model (fixture `drawn_scene.jsonl` and a scripted walk in `game/test/campaign-loop.test.ts`).
4. Rules 6 and 7: at a Wendford arrival, a scene check and a move before the decision; a proposal to move on puts it first; the arrival's pay waits for it (ENG-35): test, no model.
5. The bridge's pay-offs: a scripted free-play fight with Col writes `toll_men_fought` and `crossed_millbeck` and adds `peddlers_mark`; `the_fair_gate`, `wendford.json:88` and `bridge_again` are then drawable. A `give` to Col is refused and the decision is put. Paying through it writes `paid_the_toll` once and moves 20 copper once: test, no model.
6. Rule 8: for every drawn scene and every deed set its conditions read, the choices offered and the effects resolved equal the cards' on main before the conversion, with the human asked first: test, no model (a table of offers recorded once from the deck in the conversion PR, kept as the engine's fixture; the card bench went with the dev tools, F22).
7. Rule 13: a roster saved on main before the conversion loads and draws the same next entry: test, no model.
8. Rule 3: no player view or seat line carries a drawn scene's id, problem block, note, effects or DCs, nor its decision before it is put: test, no model (the visibility scan, a seat-wire replay).
9. A live Narrator picks by 0089, tells the ask in the opening, puts the decision when an act would settle or the world acts, and does not settle in narration (`settled_in_narration` reported, not gating). One leg, one night (`rufus_offer`) and one arrival of *Fair in Wend*, timed; more than a third of 120 minutes fails it: a live run smaller than an exit run.
10. Stas at Wendford, then the bridge: he asks at the alehouse before going on, and at the bridge the `we_know` choice is offered; he is asked first. The same small run with him at the seat: a person.
11. The exit pair (0043): *Fair in Wend* all AI, then *The Way Back* with Stas, on one build, each within 120 minutes; Stas plays his half only after the all-AI half passed: full runs.
12. The 9 night scenes stand at the roadside camp, the 12 slope and barrow scenes at the hill track, `millbeck_bridge` and `bridge_again` at the Millbeck toll bridge, and the 9 lowland day scenes at `river_road`; each loads on its place's bare scene: test, no model (`pack:check`'s place rules went with it, F21).

# Tasks

Written 2026-11-28 from design §15 after Stas answered §16, in PR order. Rows land only with table #536 (see Status). Rows 1 to 3 added 2026-12-04 from the text scenes design §8 (decision 0115, table #599); they come first.

1. API-65 the contract and engine: `place_creature.npc`, `start_fight` with `surprised`, `surrender`, `end_reasons`, `on_end` (0115 PR 1); waits on nothing
2. MAP-45 the text scene reader, the bare scene from the place record, the guard, the Narrator's tools and lines, `pack:check` (0115 PR 2), on API-65
3. MAP-46 the proof: a text copy of the Mill yard, ten openings and three fights on terra, Zoya's read (0115 PR 3), on MAP-45; it gates MAP-41 to MAP-44
4. MAP-41 the drawn-scene format and the load's §3 checks (PR 1), as a text file (0115), on MAP-46's proof
5. MAP-42 the conversion of the 50 cards into drawn scenes, the deck files deleted (PR 2, decision 0124), on MAP-41 and MAP-45
6. MAP-43 the 47 problem blocks, Rufus's and the bog-wife's stat blocks, the `alehouse_talk` line (PR 2b), on MAP-42
7. MAP-44 three road places: roadside camp, hill track, Millbeck toll bridge (PR 2c), on MAP-42 and MAP-39, starting right after the scene-pictures-from-portraits work
8. API-64 the contract: `put_decision`, `DeckState.drawn`, `DecisionOpen`, the drawn-scene entries in the campaign's start (PR 3), beside MAP-42
9. ENG-52 the server and world crate: rules 2 to 5, 7, 9, 10, 13 (PR 4), on API-64, API-65 and MAP-42
10. AGT-164 the loop, the Narrator's prompt and tools, the judge's `settled_in_narration` (PR 5), on ENG-52, MAP-45, AGT-149 and AGT-159
11. AGT-165 the runs: rows 9 and 10, then the exit pair, last

Beside them, from a review finding on table #603: API-66 a roster person the Narrator places stands as the roster holds them, on API-65; it gates the conversion of any scene at a place with roster people (MAP-42 on).

Added 2026-12-05 from `docs/design/characters-design.md` §6.9 step 3 (decision 0116, table #617), after Stas's three inputs (10:30Z) and q9 (10:40Z):

- MAP-50 quests and the world as the pack: `worlds/wend/quests/<id>.md`, `world.json`, each scene in `worlds/wend/scenes/` as it converts, the Wend packs leave `scenarios/`; on MAP-41 to MAP-44, MAP-47 and MAP-48, before or after AGT-165, not on the exit's path. 38 to 54 USD, Stas's review 0.75 to 1.0 h.
- MAP-43 also turns the deck's 47 companion notes into stances: plus 3 to 5 USD and 0.1 to 0.2 h of Stas's review.

The milestone's build grows by 41 to 59 USD and Stas's review by 0.85 to 1.2 h; no run is added.

# Status

open, no number. Opened 2026-11-28 on Stas's decision (design header) and his answers to §16. Order (Yan, design §15, §17): Sign in with ChatGPT ‖ registries ‖ MAP-41 to ENG-52 now → AGT-164 and the exit after AGT-149 and AGT-159 → M20 for scenes, if taken → «Камень A» rewritten as drawn scenes → Arachas plus glue → the Mill plus glue. Cost in `docs/roadmap.md`.

These rows were written in the design's own PR, before the design merged, as the registries rows were; they reach main only if table #536 merges (amendment on `docs/roadmap.md`).

2026-12-04: decision 0115 (`docs/design/text-scenes-design.md`, table #599; Stas answered its six questions 2026-12-04 22:46Z, «Все да») amends the format: a scene is a text file with a typed header, the generated engine files are the bare scene of the place with typed checks, and the Narrator stands the people. API-65, MAP-45 and MAP-46 come first; MAP-46's proof gates the conversion (MAP-41 to MAP-44): if the text yard fails its rows 2 and 3, the cards are not converted this way. Exit row 2 was reworded with it: the generated files no longer carry people. Repriced: build 251 to 310 USD (was 183 to 219: new rows 76 to 96; MAP-41 10 to 12, MAP-42 24 to 28, MAP-44 13 to 23, ENG-52 40 to 43); Stas's review 5.6 to 7.25 h (was 4.05 to 5.0); Stas at his Mac plus 1 to 1.5 h for MAP-46's 13 runs, 0.3 to 0.5 h of his hands. The new rows reach main only after table #599 merges.

2026-12-06, decision 0118 (table #634, Stas: the table in Rust, now, with the freeze): a row of this milestone whose code is in a folder `tasks/rust-table/milestone.md` freezes (`game/src/pack/`, `table/`, `agents/`, `seat-wire/`, `relay-wire/`) lands before that folder's freeze or waits for the cutover (CON-55) and is built in Rust; scene and quest text is not frozen. This moves the exit 7 to 9 weeks.

2026-12-11, decision 0124 (Stas's card 14:51Z; folded into this milestone at his word 15:04Z, table #692): a drawn scene plays like any text scene, and nothing is generated from scenes; only the draw by zone and moment and the decision's typed effects stay, and the table hands them to the engine when the campaign starts. At the decision the vote stays with the human first, and own move on a card goes (Stas's card, 15:14Z). Exit rows 1, 2, 6 and 12, MAP-41 to MAP-44, API-64, ENG-52 and AGT-164 are rewritten for it here; `pack:check`'s rows became load checks, since `pack:check` was dropped the same day (requirement F21 in the deletion audit). Yan reprices MAP-42 (smaller: no generator) and API-64 (a little larger).
