# A scene and a card as one thing: system design

- **Status:** Proposed. Lev Neiman, 2026-11-28, main a4396ee. Author's read: this page carries no verdict on itself.
- **Milestone:** none yet. Stas asked for it as a milestone after People, places and the picture book (`tasks/registries/`); no scope exists, so the goals below come from the ask. §9 recommends not opening it as written.
- **Asked by:** Stas, 2026-11-28: «Хочу чтобы карточка могла использовать ту же механику картинок что и сцена, для меня это одно и то же если честно. Я бы в целом хотел свести их к одной сущности. В чём сейчас ключевые различия?» After he was shown the differences he chose "pictures now, full merge later". Card pictures (the place picture's shape: file, time, deeds, people, `shows`; picked by the same function; shown in the story line, opening no chapter) go into the registries milestone's PR 3 (AGT-159). This page does not design them. AGT-159's text on main does not say so yet.
- **Decision draft:** `docs/decisions/0108-scene-and-card-one-entity.md`.
- **Read by:** §16, empty until the calling thread quotes Zoya and Vera.

Goals, from the ask:
1. When Stas writes content, a scene and a card are one thing.
2. Whatever a scene can show, a card can show too, and the other way round.
3. Nothing the player has today gets worse: card rules, the human's vote first (0062), the Narrator's card pick (0089), the engine rolling (Rule 4).

## 1. Summary

The full merge changes nothing a player sees. The pictures change what a player sees, and AGT-159 (still open) is planned to bring them: once it lands, a card shows the picture of the place it is met in, where that place has a picture that fits. Today none of the wagon packs' places does. Highsteads, Saltmouth and the road have no pictures, and the green's two show people that the wagon packs' Wendford scene does not stand there. Under the full merge the player sees the same page, the same choices and the same rolls, on a new schema, a new loader, a breaking contract line, 64 migrated files and a full exit pair on two packs. Two things a merge would seem to bring could be retold the next day. One is a card choice that leads into a place you can walk around in. The other is a card that waits while the party looks around first. Neither needs one format. Each is one mechanism on today's files, and each should wait for the first milestone whose content needs it.

The moment a player would retell, if those two mechanisms are ever built: "We wouldn't pay the toll men, so we went up the beck to ford it, and found the shepherd's drowned sheep in the reeds. We spent a whole evening there." The full merge makes no such moment.

## 2. What is the same today, and what differs

Checked against main a4396ee. Five differences were given with the ask, and two of the facts behind them need correcting.

### 2.1 Already one thing

| Fact | Scene | Card | Shared since |
| --- | --- | --- | --- |
| A place has one record (look, anchors, pictures, plans) | names `place` | plays in whatever scene is loaded | MAP-39 (table #527) |
| A person has one record (names, look, portrait) | skeleton `npcs[].person`, scene creature `npc` | `cast`, `tells`, a fight's `npc` | MAP-38 |
| A deed has one book | a check's `remember`, a fight's `on_end`, `killed_<npc>` (API-57) | a choice's `remember`, `killed_<npc>`, `own_move_<card>` | M13 (0075): Wendford's arrival cards read the Mill's scene deeds |
| The engine rolls every check | `request_check` on a scene check | a choice's `check` effect | Rule 4 |
| A picture by place, time, deeds, people | the place's `pictures` | the same shape and the same pick | planned in AGT-159, open (Stas, 2026-11-28) |

The rest of the corrections:

- **A card always stands inside a scene.** All 50 are drawn while some scene is loaded. The 19 cards whose zone is Wendford, Saltmouth or the Highsteads play in that place's scene. The other 31, the Millbeck bridge arrival included, play in the road scene (`river_road`). The engine, `scene_at` in `crates/nat20-api-server/src/campaign.rs`, gives a map place with no scene the road scene. So a scene is where, and a card is a moment met there. The two are a container and its contents, not two kinds of one thing.
- **Zone count.** By the `zone` field, 20 cards are at map places and 30 on road zones, not 21 and 29. The Millbeck toll card (`millbeck_bridge`, zone `millbeck`) sits on a zone of a single road stretch. In meaning it is the bridge, which gives 21 and 29.
- **No card is written on the fly in play.** The own move (0083, API-56) is a seat's words on a card already on the table. A "card born of a player's wish" (0071) is a proposal printed in the run report under a `dm_` id that cannot load. It becomes a card only through a content PR.
- **Counts.** 14 scenes: the Mill 6, *Fair in Wend* 4, *The Way Back* 4. 50 cards: `worlds/wend/deck/` 39, `fair_in_wend/deck/odda.json` 4, `the_way_back/deck/fenn.json` 7. Written choices per card, variants included: 2 on 13 cards, 3 on 21, 4 to 7 on 16. The validator holds 2 or 3 offered in every case (`deck.rs`, `validate`). The card's own `asked` choice is never replaced (bible, story-space 8).

### 2.2 The five differences: mechanic or format

| # | Difference | Real mechanic or two formats | Keep as |
| --- | --- | --- | --- |
| 1 | Length: a scene is many free turns with checks the Narrator picks by intent; a card is one moment with 2 or 3 written choices and typed effects | **Real.** Free play and a closed choice are two ways to play. M12 showed that a card's choices make a corridor when the player's plan is not among them. 0083 and the stake design answer that with the own move, not with a format | play: `free` or `choices` |
| 2 | Place: a scene names a place record; a card names a zone, a map place or a road stretch | **Half format.** A zone is a draw key, not where the party stands. A card stands in the loaded scene's place, so the place a card "has" is the scene's. The format half: a card at a map place could name its place record. AGT-159 needs only the loaded scene's place for that | draw key `zone`; place inherited |
| 3 | Engine: a scene loads a battlefield; a card loads none, and its fight plays on the loaded field | **Real.** It follows from 2: a card never moves the party | field: present or absent |
| 4 | Who opens it: pack order and exits, or a draw by zone and moment with the Narrator's pick (0089) | **Real.** A sequence and a deck are two machines. Saved rosters hold deck state by card id | opened: `order` or `draw` |
| 5 | Page: a scene sends a place (a chapter opener); a card sends a choices panel | **Derived.** The opener comes from a changed place or picture, the panel from choices on the table. Neither is a field | nothing to store |

Two formats that differ for a reason, and must stay apart under any merge:

- **Who reads the text (Rule 3).** A card's `text` and `text_ru` are shown to the players word for word. A scene's prose is DM only: read-aloud, what can be noticed, how to run it, DCs nearby. One entity still needs two fields with two views.
- **Flags.** Only a scene has session flags (`boss_warned`, `party_ambushes`), read by a spawn or a surprise rule in the same session. They are not deeds, and a card has none.

What is left is naming. The skeleton says `npcs` and the card says `cast`. A scene check writes `{"kind": "remember"}` and a card writes `{"do": "remember"}`. A card has `if`/`unless` and a scene has neither. That is two vocabularies for the same facts, not two mechanisms.

## 3. The one entity, if it is built

Name: **moment** («момент»). There is a `beat` field already (`social`, `exploration`, `fight`, `narrative`), so not "beat".

| Field | Free moment (today's scene) | Moment with choices (today's card) |
| --- | --- | --- |
| `id` | required; equals the engine scene id | required; equals today's card id (deeds, `add_card` and saved rosters name it) |
| `title`, `title_ru` | required | none |
| `opened` | `order` with `exits` | `draw` with `zone`, `when`, `once`, `chained`, `requires`, `owner_pick`, `scout`, `target` |
| `if`, `unless` | optional, new for scenes (nothing reads it; see §13) | as today |
| `place` | required: a place record | absent: the loaded scene's place |
| `field` | `anchors_used`, `spots`, `creatures`, `party_start`, `encounters`, `spawns`, `hazards` | absent |
| `cast`, `tells` | `cast` replaces `npcs` | as today |
| `text`, `text_ru` | absent | the players' words |
| `prose` | the DM's Markdown | absent (`note` is its one-line twin) |
| `checks` | scene checks with their intents | absent: checks sit inside choices |
| `choices` | absent | 2 or 3 offered in every case |
| `beat`, `target_minutes`, `rest` | as today | absent |

Two rules make "a card" and "a scene" two uses of one moment: a moment has `choices` or `field`, never both and never neither, and a moment with `choices` is opened by a draw. Every other combination is illegal. So the shape is a union of two field sets, half of which are forbidden in each use. Rule 3 forbids exactly that in the contract: "no optional maybe-hidden fields", and a free moment's `checks` with DCs would sit beside a choice moment's player `text`. This is where the full merge breaks down: a schema that says "one thing" in which nothing can be written in both halves.

## 4. Options

### A. One source format, compiled into today's two

The author writes moments. A generator in `game/src/pack/`, built like `pack:places`, writes the skeleton entries, `scenes/*.json` and the deck files. The engine and the contract are untouched.
- Pro: no engine or contract change. A test with no model holds it: the generated files equal today's byte for byte.
- Pro: there is a precedent. MAP-39 generates scene anchors from place records.
- Con: three formats instead of two, the source and the two generated, and an error from the engine or the deck validator names a file the author never wrote.
- Con: the source is §3's union, and `pack:check` polices which half of it is legal.
- Con: the player gains nothing.

### B. One schema, one loader, a scene is a moment with no choices

The contract defines the moment. The engine reads one kind of file. `load_scene` and the deck both draw from it.
- Pro: one word in the code, the prompt and the files.
- Con: a breaking contract line. `SceneFile` is a contract type and the deck is the world crate's, so one of them moves into the other. `CardDm`, `CardPlayer`, `scene_loaded` and `card_*` events, protocol §2 and §4.
- Con: migrates 14 scenes and 50 cards, and re-records every conformance fixture that loads a scene or plays a card. Re-tests the card bench (`game/src/play/card.ts`, `bench.ts`), the wagon table (`play/wagon-table.ts`) and the 3,429-line `deck.rs` validator.
- Con: needs a full exit pair on both kinds of pack (§10.4).
- Con: the player gains nothing.

### C. No merge: the place, the people, the deed book and the pictures are shared (taken for pictures)

The registries milestone shares the place and the people records. M13 shares the deed book. AGT-159, once it lands, shares the picture. Optionally, one docs PR adds a section to `scenarios/README.md`, "A scene and its cards". It is one table: the facts both share (place, people, deeds, pictures), the field name each uses, and the three real differences of §2.2.
- Pro: costs nothing beyond what Stas already chose. On the page a card and a scene already read as one book: a picture in the line, a chapter for a new place.
- Pro: a new author learns one model, "a scene is where you are, a card is what you meet there", and the 50 cards already fit it.
- Con: Stas still edits two kinds of file.

### D. C, plus two mechanisms on today's formats, each built only when content needs it

- **D1. A card choice that opens a scene.** A new deck effect, `{"do": "open_scene", "scene": <id>}`. The engine loads that scene where the caravan stands, the party is carried in, and the card is decided. Afterwards the road goes on from the same place. It answers litmus phrase 3, and only with a written place behind it.
- **D2. A card that waits while the party plays.** An arrival card no longer has to be decided before free play. The party may look around and talk in the scene, and the card stays on the dock until someone takes a choice or leaves. It answers phrase 4. It changes the order AGT-80 set ("a road card waits for the party's word out of a fight: it is asked before anything else", `game/src/table/loop.ts`), and it blurs who is asked first under 0062.
- Pro: each is one mechanism, picked for a phrase a player would type, and neither needs a schema merge.
- Con: D1 is a contract-visible meaning change (Rule 1: protocol, fixture, CHANGELOG line, additive). D2 may need the engine to accept actions while a card is pending (open question 7). Both are worthless without content: a ford, an inn yard, a Wendford worth walking around.

## 5. The scope litmus

The rule as given by the calling thread: list about five phrases Stas would really type at the table, and for each say whether the merged entity answers it better than today. Under 3 of 5, the milestone is not built as written. I am following this rule, which is not written on main (§15 question 8). Phrases 1 and 2 are Stas's own, from the M12 runs (decision 0083, the stake design §2). Phrases 3 to 5 are mine, built from the cards and scenes named.

| # | Phrase (gloss) | Where | Today | Full merge (B) | D1/D2 on today's formats |
| --- | --- | --- | --- | --- | --- |
| 1 | «Спросить у парня показать документы» (ask the lad to show his papers) | a card on the table (`rufus_offer`) | own move (API-56); any outcome once the stake design lands | **no better**: a card in another format is still a card | no better |
| 2 | «Хватаю его и отрезаю ему язык» (I grab him and cut his tongue out) | the bridge card, or a scene | own move on a card; in a scene, the stake design's scene stake | **no better**: the stake already covers card and scene alike | no better |
| 3 | «Не платим. Идём вброд выше по течению и смотрим, что там» (we don't pay; we ford upstream and see what's there) | `millbeck_bridge`, choice `ford` | the choice runs a delay, an Athletics check and two deeds; the party is back in the road scene with nothing to look at | **no better** by itself: the merge gives a ford no place, prose or picture | **better with D1**, and only once a ford place is written (one of the 8 stock places cut in registries §9.8) |
| 4 | «Сначала осмотримся на площади, потом решим» (let's look round the green first, then decide) | a Wendford arrival card | the card is asked first; words become an own move or an answer that leaves the card waiting; the green waits | **no better** by itself | **better with D2**, at the cost of AGT-80's order and 0062's |
| 5 | «Обещаю отпустить гоблина, если скажет, где девочка» (I promise to let the goblin go if he tells where the girl is) | Mill Scene 4 | `interrogate_persuasion`; success sets the flag `knows_cellar_layout`; the promise is kept nowhere | **no better**: a scene check's outcome can already `remember` a deed (API-57) that a Wendford card reads; that is a content line in `s4_captured_goblin.json`, not a mechanism | no better |

Result: the full merge answers 0 of 5 better. D1 and D2 together answer 2 of 5, both conditional, and neither needs the merge. By the rule, the milestone **should not be built as written**.

## 6. Records

No option adds a fact the world keeps. The table lists what scenes and cards write today, so a reader can see that a merge would move these records and leave each with the same writer and reader.

| Record | Who writes | When | Who reads | Where the player sees it |
| --- | --- | --- | --- | --- |
| Deed (`remember`, `on_end`, `killed_<npc>`, `own_move_<card>`) | the engine | a check resolved, a fight ended, a death, a card decided | a card's `if`/`unless`, a choice's, the DM's state, the judge | a later card, the DM's line |
| Session flag | the engine, from a scene check | the check resolved | the same session's spawns and surprise rules | the fight that comes, or does not |
| Deck state (`added`, `discard`, `gone`, `soon`, `pending`) | the world crate | a draw, a choice, `add_card` | the next draw; the saved roster | which card comes |
| Scene loaded | the engine | `load_scene`, or a leg's end | the loop's opening; the seat's `place` | the chapter opener |
| Under D1 only: the scene a choice opened | the engine, as `scene_loaded` (exists) | right after the choice | the loop, as today's arrival | the opener of that place |

## 7. Rules

For C, which is taken, and D, if Stas takes it. Each could be checked by a test.

1. A card id and a scene id never change in any migration or merge: saved rosters, `add_card` and deeds name them.
2. A card's player text and a scene's DM prose never share a field or a view (Rule 3).
3. A card offers 2 or 3 choices in every case its conditions allow, and keeps its `asked` choice (deck validator, unchanged).
4. A card never loads a battlefield; its fight plays on the loaded scene's anchors (unchanged).
5. D1: an `open_scene` effect comes last in its list, after every `remember`, names a scene the pack's world block lists, and is refused by the deck validator otherwise. A card with one is decided before the scene loads.
6. D1: the scene a choice opens is told after the card's outcome, as an arrival is (AGT-100's held-scene order).
7. D2: a waiting arrival card is never decided by silence. Leaving the place with it undecided takes the card's `owner_pick`, as a card does today when nobody can speak.

## 8. Carrier per owed row

No board from Zoya came with the ask, and no `owed` row is named. "No carrier yet" for every row. When Zoya's board for the Wend comes, a row owed between the Mill and the road (a promise in Scene 4, a ford) is carried first by a deed in today's scene file (§5 phrase 5). D1 is considered only after that.

## 9. Recommendation

C, which Stas already took for pictures, plus at most the one docs section. Do not open a merge milestone. Keep D1 and D2 as two backlog bullets, each with the phrase that brings it in: D1 goes with the first stock place a card sends the party to (Stas's own answer to registries §9.8), D2 with the first run in which the human asks to look around before deciding an arrival card. One sentence for Stas on what it costs the player: nothing. The full merge would cost them a milestone of nothing new on the page.

## 10. Milestone scope

### 10.1 The recommended version is not a milestone

One docs PR, `table: Scenes and cards, one table in the packs' README`. Its exit is a person: Stas reads the section and says whether, as a content author, it gives him "one thing". The PR changes no code, so it needs no run.

### 10.2 If the full merge is built anyway (option B)

**Goal.** One file kind, the moment, read by the engine and the game, for the 14 scenes and the 50 cards. The page, the choices, the rolls and the deeds stay as they are today.

**Out.** D1 and D2. New content. Card pictures (AGT-159). The stake design (M20). The 8 stock places. Any change to who decides a card, 0062's order or 0089's pick.

**Exit rows** (decision 0080, the lowest layer that tests each):

1. Each of the 14 scenes and 50 cards becomes one moment with its id unchanged. For each scene the engine's loaded scene equals today's, and for each card, under every deed set its conditions read, the offered choices equal today's: a test with no model (a migration diff test over the old and new loaders).
2. Every conformance fixture that loads a scene or plays a card replays green after its re-recording, and the diff is only the renamed fields: a test with no model.
3. A saved roster from main a4396ee loads and draws the same next card: a test with no model.
4. No player view of a moment carries `prose`, `note`, `zone`, a DC, a check id or the moment's id: a test with no model (the visibility scan).
5. The seat opens a chapter only for a moment with a field, and a choices panel only for one with choices: a test with no model (a seat-wire replay).
6. *The Silent Mill* Scene 1 to 6 all AI, and *Fair in Wend* all AI, on one build: full runs. Then Stas plays one of them on the same build: a person.

**Relation to 0043.** 0101's waiver does not fit. 0101 waived the all-AI half because that milestone changed the page and two branches. B changes how every scene loads and every card is drawn, so the all-AI half is the layer that sees it end to end, and it is needed for both kinds of pack. That is three runs, against 0043's two.

**Migration.** 14 skeleton entries, 14 scene files and 14 prose paths become 14 moments, with the prose Markdown kept. 50 cards in 8 deck files become 50 moments. `pack:places` and `pack:check` are rewritten. The generator does the migration, never a hand edit, and exit row 1 is its test.

**PRs, in order** (rows and prices are Yan's):

1. `table:` the moment in the contract crate, protocol §2 and §4, the fixture, the CHANGELOG line (Rule 1); the old formats are still read.
2. `table:` the server and world crate read moments; scene and deck loading from one reader; the old formats are still read.
3. `table:` the game reads moments: the skeleton type, `pack:check`, `pack:places`, the DM tools (`loadScene`, `pickCard`), `seatCards`, `rosterProblems`, the card bench.
4. `table:` the 14 scenes migrated by the generator, with exit row 1's diff.
5. `table:` the 50 cards migrated, with exit rows 1 and 3.
6. `table:` the old formats dropped (a breaking line in the CHANGELOG).
7. The exit runs (row 6).

The code this touches, for whoever prices it: `crates/nat20-api-contract/src/scene.rs`, `world.rs`; `crates/nat20-world/src/deck.rs`, `travel.rs`; `crates/nat20-api-server/src/campaign.rs` (`scene_at`), `session/cards.rs`; `game/src/pack/adventure.ts`, `campaign.ts`, `check.ts`, `place-records.ts`, `read.ts`; `game/src/table/loop.ts` (`sceneLoaded`, `openHeld`, `cardRound`), `tools.ts` (`loadScene`), `seat-data.ts`; `game/src/agents/dm.ts`; `game/src/play/card.ts`, `bench.ts`, `wagon-table.ts`; `game/schema/adventure.schema.json`; `contract/fixtures/`.

### 10.3 D1 and D2, when content brings them

D1: one world-crate effect, one protocol line, one fixture. Exit: a test with no model (the choice loads the named scene, the card is decided first, the deed is written before the load), then a live run smaller than an exit run, from the bridge card into the ford. D2: the loop only, if the engine allows it (question 7). Exit: a scripted walk in `game/test/campaign-loop.test.ts` (the card waits through a scene turn, and leaving takes `owner_pick`), then a live run smaller than an exit run at Wendford with Stas.

## 11. Contract (Rule 1, Rule 3, Rule 4)

- **C:** nothing crosses the engine boundary. AGT-159's picture fields are on the seat wire, which is ours and not the engine's.
- **A:** nothing crosses. The generator writes files the engine reads today.
- **B:** breaking (pre-v1, allowed with CHANGELOG lines and `check-breaking`'s list).
  - Goals: one type the engine reads for both uses. Player views keep exactly today's fields. No field is maybe-hidden.
  - Proposed: a `Moment` with two struct variants, `Free { … }` and `Choices { … }`, never one struct with optional halves (Rule 1's tagged-enum note, Rule 3).
  - Views: the DM's is the whole moment. A player sees a free moment only as the seat's place, and a choice moment only as today's `CardPlayer`. The owner view adds nothing.
- **D1:** additive. One deck effect, and the meaning that a card choice may load a scene (protocol §4, a fixture, a CHANGELOG line). Its view: `scene_loaded` as today, which players already see as the place.
- **Rule 4** is unaffected in every option: the engine still decides each roll and rules it, on a choice's check and on a scene check alike.

## 12. Failure

- C: none new.
- B: a moment that fits neither variant, or one whose id is not unique in the world, stops the run at start with the id, as a bad deck or place record does today (`pack:check`, then the engine). A saved roster that names a card id the migration lost fails exit row 3 before any run.
- D1: a named scene the world does not list makes the deck validator refuse the deck. If the Narrator does not answer, the scene still loads, and the opening falls back as any arrival's does.
- D2: if nobody takes a choice, leaving takes `owner_pick` (rule 7). If the Narrator does not answer, the card stays on the dock, as today.

## 13. Out

- `if`/`unless` on a scene (§3): no scene would read it. MAP-31 carries the deaths into Scene 6 in prose. Out until a scene must not load after a deed.
- Renaming the scene's `npcs` to `cast` and `{"kind": "remember"}` to `{"do": "remember"}`: churn in 14 files, a contract rename in the scene file, and nothing a player sees. The docs section of C names both words side by side instead.
- A card's own `place` field: AGT-159 picks a card's picture from the loaded scene's place.
- The 8 stock places: registries §9.8.

## 14. Risks

The risk under C is that Stas reads "no merge" as not being heard. He said «для меня это одно и то же». The cheapest test: once AGT-159 lands, show him on his iPhone a card with its place's picture in the line, beside the chapter opener of the same place, and ask whether it already reads as one thing. A Mill picture with a scripted card serves, because no wagon-pack place has a picture that fits yet (§1). The risk under B is the saved rosters and the deck validator. The cheapest test is exit rows 1 and 3, written before any migration.

## 15. Questions for Stas

1. **Do not build the merge milestone as written.** The litmus gives 0 of 5 for the merge itself, and 2 of 5 for two mechanisms that need no merge (§5). Do you accept that? Recommended: yes.
2. **The docs section instead of a milestone.** One section in `scenarios/README.md`, "A scene and its cards": the facts both share, the field name each uses, and the three real differences. Do you want it, and would it give you "one thing" as an author? Recommended: yes, read by you before anything else is built.
3. **D1, a card choice that opens a scene.** Should it go in the backlog, to travel with the first stock place a card sends the party to, as you answered for registries §9.8? Recommended: yes; it is the only piece with a moment to retell (phrase 3).
4. **D2, a card that waits while the party looks around.** It changes AGT-80's "a card is asked before anything else" and blurs 0062's human-first order. Should it stay out until a run shows you asking to look around before deciding? Recommended: yes. The traces of your Wendford arrivals would give the count; I have not read them for this page.
5. **If you want the full merge anyway (B),** do you accept a breaking contract line, the migration of 64 files and three full runs on one build (both packs all AI, then you), with no change on the page? Recommended: no.
6. **The name.** Should the table and the files keep "scene" and "card", the page naming neither, with "moment" used only if B is built? Recommended: keep the two words. Your sentence "the same thing" holds on the page, and in the files the two words name a container and its contents.
7. **For D2 only:** can a party act in a scene while a card is pending, as the engine stands today? I don't know. It decides whether D2 is loop-only or needs an engine change. A thread can answer it with one fixture before D2 is priced.
8. **The litmus rule.** "At least 3 of about 5 real phrases answered better, or the milestone is not built as written" is not in `CLAUDE.md` or `docs/decisions/` on main. I followed it as the calling thread gave it. Should it be written down, and by whom? Recommended: a line in Yan's scope reference, after your yes.

## 16. Read by

**Zoya** (board of the Wend with this draft among her files, 2026-11-28, cloud thread, `zoya` agent), verbatim:

> «Zoya, board of the Wend, 2026-11-28: C breaks no setup or pay-off; D1 is the only mechanism with a claim on the board, and only once a written upper-ford place is shared with `ford_mud`; D2 is not needed and works against the thesis and story-space 8 on all six Wendford arrival cards.»

Her notes, in short: a card is a deadline, the "decide" half of the thesis, and a scene is the place you live in, so the split carries story as well as mechanics. Under D2 free play on the green can answer an arrival card's own question before the card is decided (a talk with Osric about Col before `toll_man_stocks`). A D1 ford scene needs a problem block, and must be the same place record as `ford_mud`'s "upper ford". Two owed rows the draft touches need neither D1 nor D2: the bargain with Snitt (Mill s4 writes only `knows_cellar_layout`, no deed) and `forded_the_company_toll` (nothing reads it). She queues a bible amendment: "An arrival card is its place's problem at the door: it is asked before the place is played." That amendment blocks D2.

**Vera:** not run. This page adds no player-facing line under C. Under D1 the first lines would be content, Zoya's to write, and they go to Vera then.

## 17. Sources

- Ask: Stas, 2026-11-28, in the thread, quoted above.
- `docs/design/registries-and-picture-book-design.md` §4.2, §5.1, §5.3, §9.8; `tasks/registries/milestone.md`; `tasks/registries/AGT-159.md`; `tasks/registries/CON-27.md` (the held scene).
- Decisions 0043, 0062, 0071, 0075, 0080, 0083, 0089, 0101; AGT-100 in `docs/tasks-done.md` (rows 280, 528).
- `docs/design/m13-system-design.md` §4 (scene deeds); `docs/design/stake-before-the-roll.md` §2 (the phrases, the scene stake).
- `.claude/skills/zoya/references/commandments.md`, story-space 3 and 8.
- Code at a4396ee: `crates/nat20-world/src/deck.rs`; `crates/nat20-api-contract/src/scene.rs`, `world.rs`; `crates/nat20-api-server/src/campaign.rs`, `session/cards.rs`; `game/src/pack/adventure.ts`, `campaign.ts`, `read.ts`, `place-records.ts`; `game/src/table/loop.ts`, `seat-data.ts`; `game/src/agents/dm.ts`.
- Data at a4396ee: `scenarios/*/campaign.json`, `adventure.json`, `scenes/`, `deck/`; `worlds/wend/deck/`, `places/`, `map.json`.
