# The prologue's party, and the hand-off to the Mill

Status: Accepted (2026-12-28, Stas: §10's items 3, 4, 5, 6 and 9 by card on 2026-12-28, item 9 changed by his card of 2026-12-30 (decision 0178), items 1, 2, 7 and 8 on his `/lgtm` of the PR that records the cards; drafted 2026-12-27 by Lev). Decision record: 0169 (Accepted). `docs/design/creation-and-prologue-design.md` §6.2 links here for how the company is seated and how the table passes to *The Silent Mill*; in §6 only one sentence changes, and only when Decision 6 is built (§10). Read on main 040239de; the scenes are nat20-studio `references/prologue/` at 5b55fcd.

Read by Zoya on 2026-12-27 (page linked in the PR), her must-fixes folded in; Vera reads the lines when they exist. This file writes no line a player sees. Lines quoted in §10 are Zoya's, marked as hers.

**Goals, from the ask** (scope exit rows 6 and 8; design §6.1, §6.2; no scope question touches this):
1. The seven scenes play as written: the hero alone on the quay, one companion at the gate, four at the Halfway, the one who left in the scenes and never in the fight.
2. The party on Wendford green is §6.2's four, the hero has what the hour earned, and the Mill can read what the hour did.
3. The smallest mechanism that does both.

**Words.** A *route* is who left the company: Bren, Torva, Kit or Ilsa. The twelve trades map onto the four (`made_hero::COMPANY`). The *roles* are the three fields of `made_hero::PartyByRole`: `left`, `saltmouth`, `halfway`.

## 1. Summary

- The party grows in front of the player: one name on the quay, a second when the Narrator brings the companion out from under the tail, four once the pair in the yard have been met one at a time. A companion's player says and costs nothing before that.
- The one who left is in the yard under their own name and look, played by the Narrator, and the table refuses any fight that lists them.
- On the green the hero is level 2 with the picks the player made, the purse holds what the papers paid, and the Mill's Narrator is shown the deeds the hour wrote.
- **The moment a player would retell:** "We got to the village and the woman from the inn yard was at the well. Before I'd said a word she told the reeve what we did with her thief." Nothing in the Mill's Narrator remembers the yard; the world does, and now he is shown it.

## 2. Records

| Fact | Who writes it, when | Who reads it | Where the player sees it |
| --- | --- | --- | --- |
| The route: who left, who waits at Saltmouth, the two ahead; the hero's own trade | `made_hero::party_by_role`, from the hero's trade, when the table is cast (exists) | the table at each load; the Narrator's brief, as one line the table writes; each player's card notes; `pack load` | the right companion at the gate, the right name on the knight, the right "missing trade" on the paper |
| Who of the company stands in a scene | the writer, in the header's `company` (new) | the table at the load; `pack load` | the party grows in that scene |
| A companion's creature | the engine, on `load_scene.join` (new) | everything that reads a party creature | the companion acts, heals, is hit |
| A joiner not yet met | the table, from the load until the Narrator's `companion_returns` (the state decision 0159 built) | the loop (no wake), the seat (no place), the Narrator's brief | the name appears when the scene introduces it |
| The one who left, as a person | the pack's `npcs[]` entry with `role: left` (new); names, look and pronoun from that character's header | the table, which stands them under the entry's id and refuses them a fight; the Narrator | the knight on the people page by name; no turn in the fight |
| The route's notes on a companion's card, in two parts | the writers (Stas, card, 2026-12-24; Zoya's cut, her page D) | that companion's player: this route's, both parts in the prologue, the second at the Mill | how the companion speaks of who left and of the new hand |
| The endings' deeds (exists: `end_scene`; needs a `site`) | the engine | in the prologue, scene 6; **at the Mill, the Narrator, through the DM state's deeds of a site session (new) and the brief the table prints from them**; Edna's lines in Scene 1, keyed by deed (owed) | Edna's line at the well |
| The party as the prologue left it: level, XP, picks, equipment, purse; the world's memory | the engine's `save_roster`, on every exit (exists) | the engine's `new_session{roster}` for the Mill | the level 2 hero with the player's own picks; the coin |
| What follows the pack | the skeleton's `then` (new) | the table server, under H3 | the Mill opens on the same table |

Not records, and not relied on: the Narrator's and the players' notes (decision 0034). `escort_paper_marked` stays the marker §6.1 makes it.

## 3. Rules

**Seating**
- S1. A pack is *seated by role* when any of its scene headers has `company`; then every scene has it. `company` lists `saltmouth`, `halfway`, both or neither; the hero always stands.
- S2. A role that stands in a scene stands in every later scene of the list. (The engine drops for good a party creature a load leaves out.)
- S3. At a load the table sends `party`: every member already in the engine, whatever the Narrator listed; and `join`: each member the header names who is not, with their own build. The Narrator never names who joins.
- S4. In a pack seated by role the first scene's file places no party; the hero joins at the first load, in the `left` seat's handle, as at the Mill (CON-92).
- S5. A companion joins at level 2, from `characters/<id>/build.json`, at the scene's way in. The table reads each companion's class for its player from that build too, never from the first scene's file, which in such a pack places no party (S4). Today the cast reads it there (`classes()` in `live.rs`) and would refuse such a pack before its first load, at an all-AI table as well.
- S6. From the load until the Narrator introduces them, the table keeps a joiner as it keeps a companion who is away (decision 0159): no input, no model call, no place on the seat, and the brief says who is not met yet. The Narrator introduces with `companion_returns`, offered at every table of such a pack. A joiner the Narrator has not introduced comes in at the scene's first fight, at its ending or at the next load, whichever is first, and the Narrator is told. From the introduction on they are a player like any other (decision 0144) and know their card, their sheet and what their character perceives from then.
- S7. A companion's card has, for each of the other three routes, two notes: *until the green* and *after*. In the prologue a player's prompt holds both for this run's route; at the Mill, and at any table with a made hero, only *after*; with no made hero, neither. No note says who is human (decision 0156), whether the hero signed, or how the yard ended.
- S8. A paper written before the scene opens that a companion reads aloud is in that companion's *until the green* note, set off as the document, and is the same text as the scene's. Where the companion at the gate is not its reader, the watchman reads it, as scene 2 allows. The Narrator never reads a paper for a companion. A paper written at the table is on no card: its author says the terms, the scribe writes them down and reads them back (amended 2026-12-30 with the pack, studio #67: the carters' paper of scene 6 was on the scribe's card, which told an AI player the scene ahead; the wording is for Stas to confirm).
- S9. The Narrator's brief has one line the table writes from `party_by_role`: who left, who waits where, and the hero's own trade. He never works the route out from the prose: the scenes name four trades and twelve play, and "the missing trade" and "the hero's fire" turn on the hero's trade, not on who left.

**The one who left**
- O1. The owner of the show is one `npcs[]` entry with `role: left` and no name of its own; the table reads name, `name_ru`, `names`, look and pronoun from `characters/<left>/character.md`. A character the table may play this way has a pronoun written for it: Bren's is "he" (design §6.2), and his header gives none today. The creature's handle is the entry's id.
- O2. No `npcs[]` id, `stat_blocks` id or placed handle in a pack seated by role equals a companion's handle.
- O3. The table's `start_fight` tool refuses a list that names the `role: left` person, and `place_creature` stands them only as neutral. It is the table's rule and not the engine's: the engine takes a neutral participant and turns it hostile (protocol §4.4, API-60), which is right for everyone else, and only the table knows the role. A text scene has no other way to start a fight.

**The hand-off**
- H1. The book saves the hero at level 1. Level 2 comes only from the engine's level-up at 300 XP.
- H2. A pack whose endings write deeds has a `site` (or a campaign): with no world a deed writes nothing. A prologue the server cut is a saved story like any other and goes on from its save (decisions 0176 and 0178). A prologue begun anew starts the hero's saved party new, under the hero's id, from the book's level 1 hero: it never reads an earlier save of that hero, and it replaces one whose prologue was cut, so nothing of a cut run's XP, purse or deeds comes back. The table offers a new prologue only to a hero with no saved party or with a cut prologue's; beside the roster it keeps, in its own file, which pack the party last ran and whether that run ended. The party is saved on every exit. A dead hero's save keeps the world and is closed: the table writes the death in that same file and refuses that hero at a new table, in the list of saved heroes and at `then`, whether or not the roster has learnt to keep its dead (Decision 6). The roster alone would stand the hero up after its Long Rest (protocol §4.15).
- H3. The table server starts `then` only when all of these hold: the run ended in play and was not refused (`end_adventure{refused}`), stopped or timed out; the hero is alive; and it ended after its last scene, or with the whole party down after an ending its scene's header lists under `closes`. Any other end has no `then`. `then` names a pack on the same map as this pack's `site`: a world on another map is left out and starts fresh (protocol §4.15), and the prologue's deeds would not cross.
- H4. The Mill opens after a Long Rest: full Hit Points, slots and uses back, a day or more later on the world's clock (protocol §4.15). The story's two days on the road and the engine's rule agree.
- H5. On each of the two ways H3 starts the Mill the hero has 300 XP or more: by the sum of each scene's lowest ending, and by each `closes` ending on top of the scenes before it (Decision 4). A level-up not answered in the prologue is offered before the Mill's Scene 1 opens.
- H6. No scene loads between the prologue's last line and the Mill's Scene 1. The Mill's Narrator is told of the prologue only what the world remembers, and he is shown it: his brief at Scene 1 names each deed.
- H7. The well reads deeds, never a ledger balance: a session's ledger does not cross.

## 4. Carrier for each thing the scenes owe

| Owed (where) | Carrier | Tried first |
| --- | --- | --- |
| The hero alone, then two, then four (§6.1) | header `company` + `load_scene.join` | The world's four at the first scene (today). Four spawned and three kept `away`: the record puts Kit on Cork Island |
| "Something large and red", the companion under it (p2); "introduce only the pair ahead, one at a time"; the second "Kit!" (p3) | S6: the joiner is held until `companion_returns` | Shown and woken at the load: the entrance is lost (Zoya A4, A5). The first narration that names them: nothing a test can hold |
| The knight "outside the fight" (p3, p4) | O3, the table's refusal | `side: neutral` alone: the engine turns a neutral participant hostile |
| "Bren owns the show" by route | one entry with `role: left` | Four entries under `later`, picked by the Narrator: he can stand Kit beside Kit |
| Kit reads the paper himself (p2, p6) | S8: the paper in the reader's note | The Narrator reads it: §6.2 forbids him a companion's voice |
| Companions learn their part from their cards (§6.2) | S7, two notes a route | One note kept through the Mill: "the tail goes to Midwend tomorrow" is stale on the green (Zoya D) |
| Edna reads the yard at the well | the deed crosses in the roster; **its reader is owed**: the DM state's deeds in a site session, the brief, Edna as a person of the world, and her lines in Scene 1 keyed by deed, moved from p7 and her prologue page | "Exists": it did not. A site session's DM state has no `world`, Scene 1 has only "one of the women at the well", and no file outside `references/` reads a prologue deed |
| "Hand over immediately … word for word" (p7) | H6. p7's last bullet changes, and Stas should see that it does | One Narrator for both packs: the Mill's text in his prompt through the prologue |
| "What that hero gets on the way" after a lost yard | the XP of the `closes` endings (Decision 4), the Long Rest of H4, and one clause on the green (Zoya's, §10) | A level given by the table: only the engine levels |
| "The tail gets paid even if the dragon lives" on a lost yard (p2, p6) | the owner pays the signed hands in the yard before the run closes, with the engine's `give`; one sentence in the two lost closes is the writers' | Nothing: a signed hero is cheated by the company's own paper (Zoya A10). I did not check `give` to a creature at 0 Hit Points; if the engine refuses it, this goes to Out with that reason |
| The unsigned hero at the Mill | the record exists; the reader is one changed line on the green (Decision 5) | |
| A promise to Edna on the road; a rye debt paid before the green | three written endings on p7 (Decision 7) | The Narrator's notes: they end with the run |
| The hero's own line in the escort paper | none past the prologue, as §6.1 accepts until 0146 | |

Owed to the writers, none of it drafted here: `company` and `closes` in the headers; the prologue's `site`; the owner's entry in `here` where the knight stands; Bren's pronoun; twenty-four notes, with the papers in their readers'; Edna's entry and her well lines in Scene 1; p7's last bullet and its endings; the route sentences keyed on who left and on the hero's trade.

## 5. Contract

**Engine wire (Rule 1).** Three additive changes (Rule 2), each with a fixture.

1. Goal: a party creature can enter at a later scene from a build the scene file does not name. `load_scene` gains `join: Vec<CastSeat>`: each entry adds a party creature `handle`, built from `pregen` and from the roster entry of that handle if there is one, client-controlled, placed at `party_start` after those carried. A handle carried in, defined by the scene or its spawns, or listed twice is `bad_request`; an unknown build is `bad_scene`. A scene with no creature of its own loads when `join` is not empty. View: the DM's command; the creature is a party creature in every view.
2. Goal: the Narrator of a site session can be shown what its world remembers. The DM's state gains the site memory's deeds, each with what `deed_remembered` carries (the deed, by whom, the day, the contract), when a site session runs with no campaign. View (Rule 3): DM only; no player view type has the field. `cast` and a campaign's `world` are unchanged.
3. For Decision 6 (A): a roster character can be saved dead, and a scene leaves out a party seat whose roster entry is dead.

**Seat wire (`nat20-seat-contract`, Rule 1).** Goals: the window never shows the game as over between the two; it learns the new run's id, title and names; one link and one seat token serve both. Proposal: `TableEvent::End` gains an optional `then` (the next adventure's title); a window that reads it shows no end page and connects again, and the new run answers with its own `hello`. Owner's view. Additive. Not checked against nat20-app.

**Admin wire.** No new type. `TableSource::Adventure.hero` gains one sentence and a fixture: a hero who has a saved party of their own id plays it.

**Pack format** (the table's reader, studio `scenarios/README.md` and its schema): header `company` and `closes`; `npcs[].role`; skeleton `then`; two card sections a route. A pack with none of them reads as today.

**What `pack load` checks, with no model:** S1, S2, S8's one text, O1 (a pronoun included), O2; that `closes` names endings of its own scene; H2's `site`; that `then` names a pack on this pack's map whose first scene stands the four seats; that the cast of a pack seated by role finds every companion's class (S5); H5's two sums; that every deed a prologue ending writes for the Mill has a line in the Mill that names it (as built, MAP-93: a deed is for the Mill when a person of the world remembers it and the Mill's text names that person; a deed only the Mill's prose reads, such as `walked_with_the_tail`, has no such check); each card's notes; and, once for each route with that trade's level 1 template as the hero, that the engine loads every scene in order with the party and joins of S3.

## 6. Failure

- A header or card that breaks a checked rule: `pack load` fails in CI and the pack does not merge.
- The engine refuses a join in play: `pack load` walked all four routes, so what is left is the hero's own build; it is refused at the first load and the table never opens, with the reason.
- The Narrator lists the knight in a fight: refused, with the reason, and a retry (O3).
- The Narrator never introduces a joiner: S6 brings them in at the fight, the ending or the next load.
- A joining player's model does not answer at their first wake: a lost turn, as today.
- The save fails, or the Mill's session refuses the roster: no hand-off; the run ends with the reason and the party file stays as it was. The Mill never opens without the roster.
- The run was refused, stopped or timed out, or the hero is dead: no `then` (H3). A dead hero is not offered again (H2).
- The phone drops: it comes back by the seat's `resume`, as today. The server's run ending mid-prologue is Decision 9.

## 7. Out

- Where exactly a joiner stands: the way in. An anchor per joiner waits for a run that shows it matters.
- The knight hit by a spell's area in the yard: the engine's, as for any bystander.
- What a companion's player remembers of the prologue at the Mill: the *after* note and nothing else. Memory across runs is 0146's.
- Paying Edna at the Mill (Zoya A11): she is a voice at the well there, not a creature, so nobody can hand her coin. A debt still owed on the green stays owed through the Mill and is *The Way Back*'s to settle; H7 keeps her line off the ledger.
- On Zoya's board as owed and not carried by this mechanism: the two portraits, the one who left back at Saltmouth, Hannah's and the Lodger's deeds (their reader is the Midwend stop of *The Way Back*).
- A made hero at an all-AI table: CON-92's "Left", needed for the all-AI half of exit row 8.
- A made hero at the Mill with no prologue behind them: the player's skip is the ready-made Bren (design §8); the developer's `--hero` path is the implementing thread's.

## 8. PRs

Row ids, sizes and prices are Yan's; the last column is a guess for him to replace.

| # | Repo | Lands | Needs | Guess |
| --- | --- | --- | --- | --- |
| 1 | table | `load_scene.join`: contract, protocol, fixture, changelog, `gen`, server | none | S |
| 2 | table | A site session's deeds in the DM's state; the table's brief and picture facts read them | none | S |
| 3 | table | The pack reader: `company`, `closes`, `npcs[].role`, `then`; `pack places` writes no party for such a pack; `pack load`'s checks | 1 | M |
| 4 | studio | `scenarios/README.md` and the schema say the additions | 3 | S |
| 5 | table | The table seats by role: the cast with classes from the builds (S5), S3's loads, joiners held (S6), the route line (S9), the notes (S7, S8), O3's refusal; the book saves at level 1 | 3 | M to L |
| 6 | studio, then table | The prologue as a pack (MAP-58) with its `site`, `company`, `closes`, the owner's entry, Bren's pronoun, the notes; the lock bump | 3, 5 | L |
| 7 | studio, then table | The Mill reads the hour: Edna in the world's people, her well lines in Scene 1 by deed, p7's endings, the lines of Decisions 4 and 5; the lock bump | 2, Zoya, Vera | M |
| 8 | table | The hand-off: the hero's saved party with the table's own file beside it (which pack, ended or cut, dead), a prologue begun anew starts clean and one its save opens goes on (0178), a dead hero refused (H2), H3, the level-up before Scene 1, the seat wire's `then`, the admin sentence | 5 | M |
| 9 | app | No end page when a game follows; the Mill's title page; connect again | 8 | S |
| 10 | table | Decision 6 (A): a roster keeps its dead and the Mill loads with three; the same PR amends §6.2's "party of four" sentence in `creation-and-prologue-design.md` | none | M |

No core PR.

## 9. Risks

- **Most likely to sink it: the hero's handle is a departed friend's name.** On the fighter's route the hero is `bren` in every tool call and engine line, and Bren is the knight in every scene. S9, O2 and O3 are the fence. Cheapest test: `play:scene` on scenes 3 and 4, the fighter's and the cleric's routes, counting Narrator tool calls on the hero's seat in turns whose text is about the knight. More than none, and the hero's handle wants its own design.
- A table of one: scenes 1 and 2. Nobody has played that loop. Cheapest test: a scripted table, no model.
- Joiners stand on one anchor with the carried; API-109 gets likelier.
- Story XP goes to every party creature in the scene (protocol §4.14). On the green the hero has about 325 XP, the two from the Halfway 575, the one from Saltmouth 625; level 3 is 900. Cheapest test: a sum over the Mill's encounters, no model.

## 10. Decisions

All nine are decided (Stas, 2026-12-28). Items 3, 4, 5, 6 and 9 were put to him as cards and he picked on each; items 1, 2, 7 and 8 were not on cards and stand on his `/lgtm` of the PR that records the answers. The options stay written here for what was turned down.

1. **Seating** (0169, part 1). **Decided: A**, the header's `company` and `load_scene.join`.
2. **Hand-off** (0169, part 2). **Decided:** two runs on one table, chained by the saved party, started by the table server.
3. **What the player sees between.** (a) Nothing. (b) A page with the Mill's title and nothing else, which waits for a tap; leaving there loses nothing; after a lost yard the owed level-up is offered here. (c) A question whether to go on tonight. **Decided: (b)** (Stas, card, 2026-12-28), as Zoya had it. It changes p7's "immediately … no heading".
   - Nina's references (the `nina` agent, 2026-12-27; she was given the three options and no preference). Her finding: "No rule covers this boundary. Two studies, both near your case, support a visible end and an easy way out. Neither compares a silent title page (b) with an explicit question (c), so the evidence bears on (a) against the other two, not on (b) against (c)."
   - Study, near (video that rolls on by itself, not a reader who taps): [Netflix use and autoplay](https://arxiv.org/html/2412.16040v1), 76 users, 38 with autoplay off: "17-minute shorter sessions (consecutive viewings)". Opened and checked.
   - Study, near (games in general): [Players' disengagement from games](https://arxiv.org/html/2406.00189v1), 16 interviews and 111 survey answers: "the end of the level or a task is a good point to stop; otherwise it'll be an endless loop"; the authors: games should be ones "that neither trap players within them, nor push them out." Opened and checked.
   - Rule, near (modal views, not story breaks): [Modality, Apple HIG](https://developer.apple.com/design/human-interface-guidelines/modality): "Present content modally only when there's a clear benefit." It bears on (c) if the question is a modal.
   - Example and advice: [the Lost Records director on episodes](https://gamesradar.com/games/adventure/life-is-strange-director-says-dont-nod-returned-to-its-episodic-roots-in-lost-records-because-hes-not-invested-in-netflixs-binge-model) (a gap to "think about what happened"); [chapter length, Choice of Games forum](https://forum.choiceofgames.com/t/chapter-length-and-interactive-fiction/28874) ("most people are used to places to take a breath").
   - The strongest against, hers: in the autoplay study "About half of the treatment group reported that they plan to turn autoplay back on", for convenience; and Apple's [Playing video](https://developer.apple.com/design/human-interface-guidelines/playing-video): "Avoid asking people if they want to resume playback", which is about something the viewer already chose.
   - She found no game that asks "go on or stop?" between chapters and no study of chapter breaks in reading apps. Left open by her: whether a title page also needs a visible way to stop.
   - Why (b) was the recommendation put to him, mine: the two studies speak for a visible end against (a); between (b) and (c) nothing decides, and (b) is a page the app already draws for every adventure, asks nothing the player must answer, and costs one tap where (c) adds a question the game has never asked. Vera would get through (b) alone: it is the page she met when the prologue opened.
4. **The lost yard.** (a) The `closes` endings pay what is missing to 300 (250 by day, 200 at dusk); the cost is everything after the yard and Edna's account at the well; the signed hands are still paid for the tail. (b) The hero enters the Mill at level 1. **Decided: (a)** (Stas, card, 2026-12-28), as Zoya had it. Her clause for the road, hers: "The carters brought you up the valley on the wool. This morning the eldest helped you down and took nothing for the ride."
5. **The unsigned hero on the green.** (a) Nothing reads it. (b) Asked a third time. (c) Written beside the company's paper, same pay, never asked again. (d) As (c), paid outside the equal shares. **Decided: (c)** (Stas, card, 2026-12-28), which is Zoya's; the draft first had (b), and she is right that scene 6 makes a second refusal final. Her lines, hers: "There are three marks under the company's paper. Yours isn't there." Osric: "Three, and one name by itself." … "The stick doesn't mind." In Scene 6: "And these are yours."
6. **The dead** (Zoya's Z1). The roster saves a dead character as a living one. A dead hero ends the sitting, with the world saved and the hero closed by the table's own record (H2). For a dead companion: (A) they stay dead and the Mill opens with three (PR 10). That narrows a sentence of the accepted design, §6.2's "One balanced party of four for the Mill, every time": it holds for who sets out, not for who arrives, and the PR that builds A amends that sentence in the same PR so the two designs never disagree on main; (B) the bible is amended: a companion's death in the prologue does not cross, and §6.2 stands as written. **Decided: (A)** (Stas, card, 2026-12-28), as Zoya had it. PR 10 is therefore in the build of the exit pair: (B) was not picked, so no build falls back to it, and the dead never stand up unannounced.
7. **Things said that no record keeps** (Zoya's Z2). Three endings on p7, the same XP each: `promised_edna_home`, `settled_ednas_rye`, `reached_the_green` (no deed). **Decided: yes**, as Zoya had it. Her well lines, hers: "You said you'd see us home. Go on up. We'll wait." and "They've paid me, Osric. Now you."
8. **A rule where the rulebook is silent:** the table, never the Narrator, decides who joins and who is carried (S3). **Decided: yes.** Zoya agrees.
9. **A run the server ends mid-prologue** (Zoya's Z3; Guardrail 7). (a) Resume at the scene after the last ending, from the save. (b) A named exception: that hero starts the prologue again, clean: H2 replaces the cut run's save, so its XP, purse and deeds do not come back and no ending is refused for a deed already written. Zoya keeps (a). **Decided: (b)** (Stas, card, 2026-12-28), for the first build, by name. A resume restores the record and a free Long Rest, but scenes 3 to 6 lean on the Narrator's notes (the afternoon's settlement closes scene 4), so a resumed evening would play wrong until those are records too. A dropped phone is not this case. **Changed to (a) on 2026-12-30** (Stas, card; decision 0178): the saves of decision 0176, accepted the day after, keep each agent's notes, so a cut prologue goes on from its save as every story does, and the clean start is left for a prologue begun anew or one whose save is gone.

## 11. Exit rows

Refines row 6 and adds to row 3; row 8 stays the full run.

| # | Row | Lowest layer |
| --- | --- | --- |
| a | A load with `join` adds the creature; a clash or an unknown build is refused and changes nothing | a test with no model (contract fixture) |
| b | For each of the twelve trades the engine's party is one in scene 1, two in scene 2 and four from scene 3, with the right people; a Narrator who lists nobody still carries all | a test with no model (table, scripted) |
| c | A joiner's player gets no input and the seat no name until `companion_returns`, the first fight, the ending or the next load; the prompt holds this route's notes, both in the prologue and *after* at the Mill | a test with no model (table) |
| d | The owner stands under the entry's id with the left character's name and pronoun; the table's `start_fight` refuses a list that names them, and they are still neutral after | a test with no model (table tool) |
| e | Both sums of H5 reach 300; a refused run, a stopped run and a dead hero start no Mill; a dead hero is refused at a new table; a prologue begun anew after a cut run opens with a level 1 hero, no XP and no deed of the cut run; a cut prologue its save opens goes on with its level, XP, purse and deeds (0178) | a test with no model (`pack load`; table) |
| f | After a scripted prologue the Mill's Scene 1 has the hero at level 2 with the picks made, the XP, the purse and full Hit Points, **and the Narrator's brief at Scene 1 names each deed the endings wrote**; the same after a lost yard, with the level-up offered first | a test with no model (table and engine) |
| g | The Narrator names the knight by name, never acts on the hero's seat for him, introduces each companion as the scene does, and says Edna's line for the yard's deed | a live run smaller than the exit run (`play:scene`, scenes 2 to 4 on two routes; the Mill's Scene 1 from a saved party) |
| h | The phone shows no end between the two and the Mill opens on the same link | a person (Stas, on the phone), then the full run |
