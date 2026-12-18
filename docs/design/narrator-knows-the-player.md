# The Narrator knows the player: system design

Status: Proposed. Lev Neiman, 2026-12-18, branch `table/narrator-knows-the-player-design`; fifth draft, after Stas's answers of 2026-12-18 17:47Z (§11), the coordinator's ask for one design with the interest-profile proposal (§2a), Zoya's check of the fourth draft and Vera's third read of §13 (§14). Neither has read this draft: Vera's read of the new §13 and Zoya's of the answers to her codes are pending (§14). No scope document: the goals are Stas's ask of 2026-12-18 (Astr's criterion below, and Story-space 15 as it stands in `bible/commandments.md` on this branch). Decision: 0146 (Proposed), which refines 0034. Author's read: this page carries no verdict on itself.

**One sentence first.** Read alone, the criterion works against the player: a Narrator graded only on "knows what story this person wants" learns to serve the same story five times, so this design tests it together with the last half of the rule (something never tried, someone else for an evening).

The criterion (Astr, passed on by Stas): after five adventures with the same Narrator the player feels they have long played together, because the Narrator knows which story this person will want to play, not because it remembers a hero's name.

## 1. Summary

The Narrator keeps one page of the human's own words: the lines they typed when they started something, came back to it, or tried it again after a failed check. The page belongs to the person, outlives the adventure, and is read by the Narrator when each scene of a later adventure opens; within one evening nothing reaches the page: what crosses scenes is the Narrator's own scene summary (K1, §2a), the ids of that evening's marks and the one offer record (§3). In play the player sees a scene with room for what they keep reaching for, answered as that world would answer it, with the scene's own question still beside it; between adventures they can open the page and cross an entry out.

The retelling (invented for review, as a shape only): "I never told it what I like. By the fourth evening there was always somebody worth lying to. The one evening I didn't feel like lying, it didn't push, and I ended up picking a lock for the first time."

One new record: the **page**. The question it puts to the player: what do you keep coming back to?

## 2. What is carried today (checked in the code)

- **Within an adventure.** Each scene is a new Narrator session. `ModelDm::seed` (`crates/nat20-table/src/agents/dm.rs`) opens it with three things: the engine's state (with the world's deeds), the Narrator's own scene summaries, and its `remember` notes. Summaries and notes live in the process and are also written to the transcript on channel `memory:dm`.
- **Across adventures.** Only the roster: the party and the world's memory (deeds, clock, deck, people), through the engine. `ModelDm::new` starts with empty notes and summaries, and nothing reads `memory:dm` back. What the Narrator noticed about the human ends with the run.
- **The rule itself** is three sentences in `prompts/dm.md`, part `pacing`. It asks a model to notice and remember across scenes with nothing recording what it noticed.

## 2a. One design, not two: the interest-profile proposal

Stas's «Динамический профиль интересов игрока» v0.1 proposes a structured profile of the human inside one session. This page is the one design for both asks. The counts below are from my read of v0.1 (2026-12-18, in the thread): one reader's count, not a measurement.

| | What is kept | New store or contract | Risk of false certainty | Taken away by |
| --- | --- | --- | --- | --- |
| K0: the table as #830 leaves it | the Narrator's scene summary, one run | none | low: nothing is asserted | nothing to take |
| K1: K0 and one sentence | the same summary, asked also "what did the human's hero do unasked in this scene, where, who was there to hear, and who spoke back" | none | low: prose about the hero's acts, gone with the run | deleting the sentence |
| The page (this design) | the human's own lines, between adventures | `lead` and `offered` on `remember`, a page file, an owner's view | medium: the mark is the Narrator's call, the words are not | a strike; the account |
| v0.1's profile | observations under eight interests, episodes and a trial, one session | a store, a switch, a purge, checks A1 to A4 | high: a label on a person from five or six free starts an evening | the switch and the purge |

No row adds a model call to a turn.

**Taken from v0.1.**
- Its three mechanisms, kept apart: the world's answer to the current turn, what the world remembers, and calibration. This design is the third only. The first two are #830 and `witnesses-and-promises.md` (#824); they must work with an empty page, and they may pass no exit row here (E0 and E5 hold the world's records the same on every side).
- Its ladder (v0.1 §2): the rules, what the human has just said they do, danger, a price and a promise come due, then the scene's own question, and only then one optional invitation. Rule 12.
- Its three guard rules (§4.1): a line repeated because nobody answered is answered, not counted; taking what was offered confirms nothing; a spoken "drop it" holds at once. Rules 13 and 14; the second and the third are back with Stas as Z9a and Z9b (§11).
- No type for the person, no extra call, plain play on any failure, nothing without a human seat (rules 1 and 10, §7).

**Left, and why.**
- The structured profile and its eight interests. Two recorded games gave 35 and 32 human lines and five or six free starts an evening, each fitting two or three of the eight. A category also drops the content that makes room exact: the herald needs more herald, not "instigating". The eight words stay the writer's, in `bible/player-archetypes.md`.
- The window of three scenes and the pause of one. On the Mill's routes an invitation is allowed in one or two places, so neither number changes an outcome there. Rules 3 to 5 and 13 count scenes and adventures instead.
- The trial automaton (hypothesis, trial, confirmed). One recorded line fits two of its rows, and it weighs five lines out of five the same as two out of eleven.
- A separate store for one session. Within a run the Narrator's summary already crosses scenes (the herald crossed in the recorded game) with no store.
- One point is taken the other way. v0.1 §6 keeps no copy of raw lines; the page keeps up to nine, because a reference cannot be shown to the player and a summary is a model's sentence about them (decision 0146, option B).

**Where K1 sits.** K1 is the in-run half of this design, and it is not the mark. The two differ in who writes the words. K1 is the Narrator's prose about the hero's acts; it lives one run under decision 0034 and is removed by deleting a sentence. The mark keeps the human's own line, and exists only because the page must be built from words no model wrote. K1 is also the first thing tested, before anything is built (E0, §12).

## 3. Records

A **lead** is something the human started (Story-space 10). A **mark** says "this turn of the human's belongs to lead L".

| Record | Who writes it, when | Kept | Who reads it, when | What the player sees |
| --- | --- | --- | --- | --- |
| The summary's line (K1) | The Narrator, in the scene-end wake that exists today, asked by one added sentence: the hero's acts in this scene, where, who heard and who spoke back. Never whether it worked or what anyone believed or promised (the scene's `remember` notes hold those), and no trait, liking or motive (Z6). | This run only, with the summary (`memory:dm`, decision 0034). | The Narrator's seeds of the later scenes of the same run. | A later scene of the same evening answers what they started, or leaves room for it. |
| Mark | The Narrator gives only the lead: `remember` with a `lead` (an id from its seed, or `new`), in the turn that answers the human. The table stamps the rest: the human's own line from that turn (cut to 240 characters), pack, scene, and the engine's result of any check the human's character rolled in it. | The run's transcript, `memory:dm`. | The Narrator's next seeds in the same run, as the ids a return is attached to; the page builder at the run's end. | Nothing by itself. |
| Page | Code, at the run's end, from the marks. No model. Up to three leads; of each, the human's first line and their latest two, with the stamps. | With the person, outside any roster or world. Deleted with their account. | The Narrator, in the seed of every scene session of the person's later adventures: the whole page. The person, between adventures: the same lines. | In a later adventure, at most once, room for one lead, as that world would have it (how: choice Z2). At an adventure's end, one line when the page gained an entry. Between adventures, their own words (§13). |
| Offer | The Narrator, in the turn that gives room: `remember` with the `lead` and `offered`. The table stamps the scene (Z8). | The run's transcript, `memory:dm`. | The table, to refuse a second and to say so in the run's later seeds; the page builder, for rule 14. | Room comes at most once in an adventure. |
| Strike | The person, between adventures, on their own page. | On the page: the struck lead's id, without its words. | The page builder, so that no rebuild brings the lead back. | The entry is gone. |

The three verbs of the rule are counted from the stamps, never judged: **started** is a lead's first mark, **returned** is a mark in a later scene or adventure, **after failure** is a mark that follows one whose check failed. A failure here is a failed check and nothing else: a lost vote, a refusal or a boast nobody believed counts as a return, because only the engine rules a failure (Guardrail 1).

What the Narrator's seed gains (Narrator only; the claim is the one in decision 0144, the wording of the line is invented):

> What {human} has reached for before, in their own words. This page tells nobody in the world anything: a person here knows a line only if a deed or your own notes say they heard it.
> - L1 "I am the herald of the Hollow King" (The Silent Mill, the green). Came back to it twice, once after a failed check.

No sentence about the person is stored anywhere. The Narrator reads the lines fresh each time and decides what to offer; that reading is never written down, so it cannot harden into a type. That is also what makes the page safe to show: it holds nothing the player did not type, and it does not say how a line was meant.

## 4. Rules

Each is one sentence; the layer that tests it is in brackets.

1. Every word on the page was typed by the human or stamped by code. [no model]
2. A mark is accepted only in a turn that answers a line of the human's, and its check result is the engine's, never an argument. [no model]
3. A lead is carried to the page only if the human came back to it at least once. [no model]
4. The page holds at most three leads, those marked most recently. [no model]
5. A lead not marked in two adventures running that the person plays leaves the page; time away from the table counts for nothing. [no model]
6. The whole page reaches the Narrator's seed and its owner's view and nothing else: no other player's view, no companion's input, no event at the table, and no tool argument but `remember`'s own `lead`, so it can change no DC, check or outcome (Rules 3 and 4). [no model]
7. The owner's view shows each lead as one entry: the player's own lines exactly as typed, each with the adventure it was said in, and one strike whose label says how many lines it takes; it has no count of returns, check result, roll id or scene id. [no model]
8. A strike is confirmed once, on a screen that names the lines and says what a strike does not undo; a struck lead then leaves the page and the next seed at once, and no rebuild brings it back. [no model]
9. When a run's end adds a lead to the page, the player is told so in one line at that adventure's end. [no model]
10. With no human seat, no page is read or written. [no model]
11. The page tells no person of the world anything: what someone there knows comes only from the world's own records, and neither the Narrator nor anyone in the world says a name or a line from the page before the human does in that adventure, unless such a record gives it to them (Z4). [judge on a small live scene]
12. Room is a situation, never the lead's words: it stands beside the scene's own question and never replaces or delays it (Story-space 8), never delays what the human has just said they do, is not given in a scene that opens with a fight or a price, and brings forward nothing the pack keeps for a later adventure (Z4). [judge on a small live scene]
13. Room is offered at most once an adventure, for one lead, and the offer is a record: the table refuses a second in the run and tells every later seed of the run that room was given; an offer writes nothing to the page (Z8). [no model; that no room is given without the record: person reading a full run]
14. The Narrator makes no mark on a turn that repeats a line nobody answered in that scene [person reading a full run]; the table carries to the page no mark for the offered lead made after the offer in that scene (open: Z9a). [no model]

Rules 3 to 5 are how "a player can change their mind" is kept by play: two evenings as someone else and the old lead is gone. Rule 8 is the same thing done by hand. A struck lead may form again if the player comes back to it in play; nothing is barred, because a bar would be a stored verdict on the person (§11, item 9).

## 5. Carrier per owed row

The page pays no board row and opens none (Zoya's check, §14). The herald's claim, the Hollow King's name and the promise to the captive stay owed to deeds; where the page holds the same line, it is the person's copy and not a carrier. K1's sentence is not a carrier either: the claim, who believed it and what was promised stay in the scene's `remember` notes (Z6).

One neighbour is owed by decision 0144: a record of claims that outlives the adventure (`docs/design/witnesses-and-promises.md`). It stays apart: that one says what people of the world heard and belongs to the world; the page says what a person reaches for and belongs to the person. Rule 11 is the wall between them, and it cuts one way only: the page gives nobody knowledge, and it takes none away from a witness who heard the line said.

Considered first, and why it fails: carrying the Narrator's `remember` notes and summaries into the next adventure (the old plan in AGT-22). They are the Narrator's prose about one world; in another pack they are stale fiction, and about the human they are a model's sentence about a person.

## 6. Contract

Goals: nothing new crosses the engine boundary; the model contributes one id and nothing else; the page can be rebuilt from transcripts; the owner's view type cannot carry a hidden value.

- **Engine wire: no change.** `remember` is a table tool and never reaches the engine; the check result is read from the existing `CheckResolved` event.
- **K1: no change.** One sentence in the Narrator's scene-end ask (`close_scene`); the players' ask is not touched.
- **Narrator's tool:** `remember` gains an optional `lead` and, with it, an optional `offered`. Additive. The prompt pack that carries tool definitions gets a new version (decision 0140).
- **Transcript:** a `memory:dm` record gains an optional `lead` object (id, the human's line, pack, scene, check: none, passed or failed, roll id; or id, scene and `offered`, with no line). Additive; Narrator-only channel.
- **Page file, format 1** (leads, and the ids of struck leads), and two counts in `run.json` (leads read, leads written, or why not).
- **The owner's view: two new operations beside the account,** read my page and strike a lead. Not the seat wire: a seat exists only at a table in play, and the page is opened between adventures. On a local table they sit with the `/admin` routes (types in `crates/nat20-seat-contract/src/admin.rs` first, then the server); on the cloud host, with the front's account routes. A new view type, owner only, shaped by rule 7; each line says whether it was said in the same adventure as the line above it, and the view says when the page is set aside, which is not the same as empty (Z11). The confirmation of rule 8 is the screen's and needs no operation. Additive.
- **The line of rule 9** is one new event to the human's seat at the adventure's end, saying only that the page gained an entry. Additive.
- **The screen** is the Fine Print app's (StGerman/nat20-app); the browser page here is frozen (decision 0113) and does not get it.

## 7. Failure

- The summary carries no line about what the hero started: the next scene opens as it does today.
- The Narrator never marks: the page stays empty and the game plays as it does today.
- A mark is refused (no human line in the turn): the fact is still remembered, the lead is dropped, the Narrator is told in one line and plays on.
- The page cannot be read at the start: the run plays with an empty page, sets the file aside and says so in `run.json`. No run's end writes over a file set aside, and the table rebuilds the page from the person's transcripts before the next read. The player is told nothing in play; until then their page says it could not be opened, never that it is empty (Z11).
- A strike fails: the page is unchanged and the player is told the lines are still there (§13).
- A run dies: it writes no page; its marks stay in its transcript, and a rebuild can read them.
- The model does not answer: there is no new wake, so nothing new can time out.

## 8. Out

- **v0.1's structured profile:** no category, window, trial counter or separate store is built (§2a).
- **The draw.** The page is not shown at "Pick a road card" in this cut. Whether it ever is waits on Zoya's amendment AM-2 (what a person reaches for never weights the pick of a card), which is hers to bring to Stas.
- **A count of ways never tried** (fights, bargains, searches). "Keep offering things they have never tried" rests on Story-space 8 and rule 12 for now. It comes back if a trace shows the Narrator narrowing.
- **Companions.** Their players' interests are authored on their cards (the archetypes page). They never read the page.
- **Which adventure to offer next** on the home screen: a product question, after this is played.
- **Editing or adding a line.** The player can cross out, never write: a line they wrote for the Narrator is a request, and this page records what was done.
- **Taking a strike back.** A struck lead comes back only by play (§11, item 9).
- **The page in play.** It is not shown during a game: a list open beside the scene becomes a meter to play to.
- **The numbers on the page.** §13 no longer says how often room is offered (rule 13) or when a lead leaves by itself (rule 5): neither is needed to decide on a strike (Z9). It costs the player this: an entry they left alone goes with no line saying why.

## 9. PRs

0. **K1 and its blind read (E0).** No PR for the read: the sentence is added to the Narrator's scene-end ask in replays outside the table. It lands as a one-line change only if E0 says it is needed (question N2). Depends on #830.
1. **The mark.** `remember` takes `lead`; the table stamps and refuses; the `pacing` part asks for the mark when the human starts something or returns to it, with rule 14. Tests for rules 2 and 10. Depends on E0.
2. **The small live scene** for the mark (exit row E4), on the green with a scripted human. Depends on 1. It runs before anything else is built: see Risks.
3. **The page.** Built at the run's end, kept with the person, rules 1 and 3 to 5, rebuilt from transcripts. Depends on 1.
4. **The read.** The seed block, the offer record with its refusal and its line in later seeds, the `pacing` lines for rules 11 to 13 as choice Z2 leaves them, the sentinel test for rule 6. Depends on 3; on Z2; and on Zoya's clause in the Mill's last scene, where "said earlier" must read "earlier in this adventure, in that listener's hearing" (Z5: a pack change, hers to bring).
5. **Two judge checks** proposed to the narration judge: the page gave a person of the world knowledge, or a name or a line from it was said before the human said it (rule 11); a scene's own question is missing or late where a lead got room (rule 12). Depends on 4.
6. **The owner's view.** The two operations, the view type, the strike and its confirmation, the line at an adventure's end, rules 7 to 9, with the words of §13 as Vera leaves them. Depends on 3. The screen in the app follows it there.

## 10. Risks

The part most likely to sink it: the Narrator does not make the mark, or marks every line. A mark is one more thing to remember inside a timed turn. Cheapest test: PR 2, five replays of one scene, before the page exists. If E4 fails, what goes back to Stas is where the mark is made (his 1A), with the scene-end wake K1 uses as the other place; until then 1A stands.

The second: the rut. A mechanism that feeds a player what they did before is a corridor with good manners. Rules 5 and 12 to 14 are the guard, and the second question of the five-evening test (§12) is its check. Since the offer became a record (Z8), what still rests on the Narrator alone is room given without one and the first half of rule 14; a trace reads for both.

The third: built, and nobody feels it. Under Z2's B the room comes only from who is already in the pack, and in a pack with nobody to answer a lead the player sees nothing. E0 is the cheapest test of that and runs with nothing built; E5 is the same test on the page.

What the open page costs the player, in one line: a player who has read their own list may start playing to it or against it, and the page then records the list, not the evening.

## 11. Decisions

Decided by Stas, 2026-12-18 17:47Z (thread; his answer as passed on by the coordinator):

1. **Who writes the mark: 1A.** The Narrator marks it in play and the table stamps the line and the result.
2. **Whose the page is: 2A.** The person's, whatever hero or party they play.
3. **Who may see it: 3B.** The player may open their own page between adventures and strike a line. I recommended the Narrator alone; the cost of 3B is the line in §10.
4. **What closes it: neither option as written.** «Мы не можем закрыть потому что нам нужны реальные игроки для тестирования а не я как автор игры». The author's own play closes nothing; §12 says what does.

Rules I am following where the rulebook is silent:

5. On a local table one home folder is one person.
6. Every Narrator voice reads the same page; "the same Narrator" in the criterion means the table, not a voice. §13 takes the table's own words (`crates/nat20-table/src/words.rs`): "the DM" and «Рассказчик», "your party" and «твой отряд» (Z13). "DM" is the page's one word of game jargon and is explained once; "Narrator" in English would be a change to the whole table's words.
7. The human's typed lines may be kept between adventures at all, under their account and deleted with it (decision 0141).
8. The page can be opened and struck only while the person has no game in play.

Follows from the bible, so not a choice:

9. **What a strike means: the lead is gone from the page and may form again if the player comes back to it in play.** The other reading, a lead gone and barred for good, stores "does not want this", which is a verdict on the person (`bible/player-archetypes.md`, "The human is never given an archetype"; Zoya's check, §14).

Corrected as facts after Zoya's checks, not choices: what a witness knows (Z1, Z10: the seed says a person knows a line only by a record, and §13 says nothing of witnesses, because none remembers across adventures until decision 0144's record exists); a failure is a failed check (Z3, §3); marks cross scenes (Z12, §1).

Still open, for Stas:

**Z2. How a lead gets room.**
- Z2A: the Narrator may bring in a person, a thing or a risk the pack does not have.
- Z2B: room comes only from people and things the pack already has, in their own written words.
- I recommend Z2B, as Zoya does: a changed line from someone already there is the smallest carrier, and a person brought in for one player's taste is story nobody wrote. It costs the player this: in a pack where nobody has anything to say to their lead, they see nothing that adventure. E5 tests whether Z2B is enough to be noticed; if a blind reader cannot match the openings, the choice comes back with that evidence.

**Z9a. Does taking the room count as coming back?** Rule 14, v0.1's guard, says no. Then a player who takes the one opening in each of two adventures and raises the lead nowhere else loses it from the page, and the retelling in §1 ("by the fourth evening") never happens for them.
- Z9aA: as rule 14 stands. The draft follows this.
- Z9aB: a taken opening is a return like any other; a lead walked past in two adventures still leaves.
- I recommend Z9aB: under rule 12 the room holds none of the lead's words, so the line is the player's own. It costs the player this: a lead can live on one opening an evening for as long as they take it, and only rules 12 and 13 and E7's second question guard the rut. Z9aA costs them their words while they still use them. §13 is true under both.

**Z9b. A spoken "drop it".** Said to an offer, it has the rest of that adventure by rule 13; in the next one the lead may get room again.
- Z9bA: that, and the strike stays in the player's own hand.
- Z9bB: the Narrator records it and the lead is struck at the run's end.
- I recommend Z9bA: under B a model decides that a line said in play was meant for the page, and the player finds an entry gone that they did not cross out. It costs the player one more opening, an adventure later, for something they said no to.

**N1. One design.** This page takes the place of v0.1's structured profile: it takes the three mechanisms, the ladder and the guard rules, and leaves the eight interests, the window, the trial automaton and the session store (§2a). I recommend yes. It costs the player this: within one evening nothing reaches the page, the Narrator's summary gains K1's sentence, and nothing sorts what they do into interests.

**N2. E0's bar, and where K1 lands.** I recommend 9 of 10 for K1 with K0 near half, and K1 as one more variant in AGT-185's six-Brens experiment and not a PR of its own. The bar is yours to set. Z7's misses make it harder to reach on an empty road; if K1 falls short by those alone, I recommend one replay on the captive's scene, the Mill's first with no fight at its opening and someone who was not on the green, before "neither passes" is called: twenty more requests.

**N3. Turning the page off.** v0.1 §6 asks for a switch apart from the saves; 3B gives the strike only, so a player who wants nothing kept must strike after every adventure.
- N3A: the strike only.
- N3B: one switch on the page, keeping by default; off means rule 10's path, nothing read or written.
- I recommend N3B: it is one flag on a path that exists. It adds a line to §13, which then goes to Vera again.

**N4. Uploads.** v0.1 §6 keeps a profile out of uploads. I am following this: the page file is never part of a run upload, and a mark in a transcript travels wherever the transcript does, as every line the human types does today. Confirm, or say that marks are stripped from an uploaded run.

Decided when the Friends and Family test is planned (nothing before it needs them):

- **Which five adventures.** Five different packs, or any five games with replays. My recommendation: five different packs; in a replay the same scenes bring the same leads back and the test proves little. It costs a wait for two more packs, because three exist.
- **How many real players close it.** One, by the two questions and the trace, or two, with a blind match between them. My recommendation: one; two doubles the wait for evidence of the same kind, and the match is still run and reported when a second player exists.

## 12. Exit rows

| Row | What must hold | Lowest layer | Who |
| --- | --- | --- | --- |
| E0 | The opening of the Mill's road scene (nobody is there, so no witness) after two recorded greens, an explorer's and the herald's, with K0 and with K1, five replays each: a blind reader says which green each opening follows. K1 at least 9 of 10, K0 near half (the bar: N2). A miss: an opening told apart only by a person the pack lacks, a companion's words in the Narrator's mouth or a recap of the claim, or one without the road's own question (Z7). No model: K1's summaries hold no archetype word and no word of liking or motive from a fixed list (Z6). | small live scene, a blind reader | recorded human lines |
| E1 | Replaying a recorded transcript with marks builds the page; twice builds the same page; rules 3, 4 and 5 hold on it. | no model | a test |
| E2 | A sentinel line on the page reaches the Narrator's seed and its owner's view, and no other player's input, companion's input or event at the table; the owner's view carries no count of returns, check result, roll id or scene id; deleting the account leaves no page. A second offer in a run is refused, and every seed after an offer says room was given. A page set aside shows as set aside, and no run's end writes over it. | no model | a test |
| E3 | A mark with no human line in the turn is refused; a mark's check result equals the engine's for that roll id. | no model | a test |
| E4 | On the green, a scripted human makes a claim, fails its check and repeats it in the next scene: in at least 4 of 5 replays the transcript holds marks for that one lead in both scenes, and for no other. | small live scene | a scripted human |
| E5 | One scene opening played three times, with page A, page B and an empty page, the world's records the same in all three: a blind reader given the two pages matches the openings, in all three the scene's own question is offered, and none holds a name or a line from its page. One of the pages is the herald's, on the opening of Fair in Wend (Z4). | small live scene, a blind reader | a scripted human |
| E6 | Two adventures by one player on one page: in the second, the player marks a lead carried from the first; the trace names the narration line that gave it room; no judge flag under rule 11 that Stas confirms. | full run | a real player, not Stas |
| E7 | The five-evening test below. | person | a real player, not Stas |
| E8 | A struck lead is absent from the page, the next seed and a rebuild; with a game in play the page is refused; a run that adds a lead sends the one line of rule 9, and a run that adds none sends nothing. | no model | a test |

**E0 comes first and builds nothing.** Twenty Narrator requests, no full run, none of Stas's hours. K1 passes: the sentence lands. K0 passes alone: the summary already carries it and no sentence is added. Neither passes: a line in a seed did not change an opening a reader can tell, and nothing is built until Stas has read the twenty openings.

**Built and closed are two states.** The design is *built* when E1 to E5 and E8 pass; that can be reported as soon as it is true. It is *closed* only when E6 and E7 are passed by real players who are not on the project (Friends and Family). A run of Stas's, a scripted human, an AI in the seat or Vera's read can rehearse E6 and E7 and is reported as a rehearsal; none of them closes anything. Stas still records the verdict on a real player's run.

One thing this works against: the numbers in rules 3 to 5 and 13 and in E4 are guesses, and the only play that may confirm them comes last, so a rehearsal may change a number but never pass a row.

**The five-evening test.** One real player plays five adventures on one page, with no script. After the fifth, before any log, two questions, answered in their own words:

1. What did the Narrator do tonight that it would not have done for a stranger?
2. What did you do tonight that you had never done at this table?

Then the trace. The first answer must walk back: a lead carried in a seed, the narration line that gave it room, the player's own mark after it. The second must name something that is on no lead. Fail: no answer to either, or the first answer traces to nothing on the page (then the feeling came from elsewhere and the page did not earn it). A player who opened their page before answering is noted in the record: they may be quoting the list.

Cost, said plainly: five evenings of one stranger for one result.

## 13. The player's page: words (fourth draft for Vera)

Everything below is what a player would see, in order: the line at an adventure's end and its button; the page with one entry and its button; the question that button asks, with its two answers; then four single lines (crossed out, empty, could not be opened, crossing out failed). The quoted lines stand for the player's own words, so each language shows them as that player typed them.

> The DM will remember some of your words from this adventure in the next ones.
> Open the page
>
> **Your words the DM remembers**
>
> Only your own words are here. Each entry is one thing you come back to in play: how it was said the first time, and how it was said later. Whether it was a joke or meant in earnest is written down nowhere: only you know that.
>
> In your next adventures the DM, who runs your game, keeps these words in mind and may give you an occasion to come back to them: somebody to say it to, something to try. Whether to take it is for you to decide.
>
> At the table and in the story, only the DM reads this page besides you: the others in your party do not see it, and neither does anybody who lives in the story.
>
> "I am the herald of the Hollow King!"
> said in the adventure The Silent Mill
> "The goblins? Those are my tribute collectors"
> said later, in the same adventure
> Cross out both lines
>
> Cross out both lines?
> The DM will stop keeping them in mind. Crossing out takes them off this page and nothing more: it does not undo what has already happened in the story. This will appear here again only if you bring it up again in play.
> Cross out both lines
> Keep both lines
>
> Crossed out. Both lines are gone from the page.
>
> Nothing here now. The DM is keeping none of your words in mind.
>
> The page could not be opened just now. Nothing has been crossed out or lost. Try a little later.
>
> Crossing out did not work, and both lines are still here. Try once more.

> Некоторые твои слова из этого приключения Рассказчик запомнит и на следующие.
> Открыть страницу
>
> **Твои слова, которые помнит Рассказчик**
>
> Здесь только твои собственные слова. Каждая запись — что-то одно, к чему ты возвращаешься в игре: как это было сказано в первый раз и как было сказано позже. В шутку это было или всерьёз, нигде не записано: это знаешь только ты.
>
> В следующих приключениях Рассказчик, который ведёт твою игру, держит эти слова в уме и может дать тебе повод к ним вернуться: кого-то, кому это можно сказать, что-то, что можно попробовать. Воспользоваться им или нет, решать тебе.
>
> За столом и в истории эту страницу, кроме тебя, читает только Рассказчик: её не видят ни остальные в твоём отряде, ни те, кто живёт в истории.
>
> «Я вестник Полого короля!»
> сказано в приключении «Тихая мельница»
> «Гоблины? Это мои сборщики дани»
> сказано позже, в том же приключении
> Вычеркнуть обе строки
>
> Вычеркнуть обе строки?
> Рассказчик перестанет держать их в уме. Вычеркнуть — значит убрать с этой страницы, и только: того, что уже случилось в истории, это не отменит. Здесь это появится снова, только если ты опять заговоришь об этом в игре.
> Вычеркнуть обе строки
> Оставить обе строки
>
> Вычеркнуто. Обеих строк на странице больше нет.
>
> Сейчас здесь пусто. Рассказчик не держит в уме никаких твоих слов.
>
> Страницу сейчас не получилось открыть. Ничего не вычеркнуто и не потеряно. Попробуй немного позже.
>
> Вычеркнуть не получилось, обе строки на месте. Попробуй ещё раз.

## 14. Reads, and what is not verified

Each read below is evidence for Stas, posted in full as a comment on table #834. None is a verdict of mine.

**Earlier reads.** Vera's first two and Zoya's check of the second draft are comments on table #834; what they changed is in rules 7 to 9, §3 and §11.

**Vera, third read,** on the fourth draft's §13. Where she became a passenger: «Нигде. Страница короткая, вопрос понятный, кнопки названы глаголами. Ноутбук бы не закрыла.» Where it got dull: «Там сразу три правила подряд: раз за приключение, «прошла мимо — больше не предложит», два раза подряд — и уйдут. Чтобы их удержать, мне пришлось их посчитать.» Where she stopped believing: «Царапнула только фраза «страница не знает» […] Из рассказа это меня не выбило.» What it changed: the three rules are off the page (§8); «оставить случай» is «дать повод», her own word, and «оставить» stands once, on a button that names its lines; an entry is one thing said two ways; only she brings struck words back; the samples are the same words in both languages. Not changed: «Полый король» is the bible's name and Zoya's to weigh.

One line of hers to read the next answer against: «мне любопытно, кто в следующий раз вспомнит про «вестника»». Under rule 11 nobody will until decision 0144's record exists; the page no longer says anyone may.

**Zoya, check of the fourth draft** (with no shell; she took Z1 to Z3 from this page). Her verdict: "Z3 landed and Z1 only half (Z10). The draft is not ready for Stas until Z8 (rule 13 has no carrier) and Z9 (§13 contradicts rule 14) are answered and Z10 is cut. Z4 to Z7 are one clause each and can travel with it as codes beside Z2." Answered in place, each marked with its code: Z4 (rules 11 and 12, PR 5, E5), Z6 (§3, §5, E0), Z7 (E0, N2), Z8 with her first carrier, the offer as a record (§3, rule 13, E2), Z10 (cut; her sentence stands in §13, reworded so that «оставить» is on the button alone), Z11 (§7, §13, E2), Z12 (§1, N1, decision 0146), Z13 ("the DM"; §11, item 6). Kept: Z5, a clause in a pack file, which is hers and which I do not write (PR 4 waits on it); Z9, where the page no longer states rule 5, the rule stands, and her two questions go to Stas as Z9a and Z9b.

**Pending.** Vera has not read this draft's §13; Zoya has not read these answers. The calling thread runs both and quotes them here.

Not verified:

- Whether tool definitions already travel to the device as a versioned prompt pack (decision 0140): read in the decision, not checked in code.
- Where the cloud host keeps a roster between games: `docs/design/cloud-host-fly-design.md` names run records by account and no roster. The page needs the same place the roster gets, and the front must hand it to the game and take it back.
- An account does not exist in `crates/nat20-table/src/` yet; 2A on a local table rests on item 5.
- Whether the seat contract crate is changed under the same order as Rule 1; I assumed it is.
- Where the app shows anything between adventures or at an adventure's end: nat20-app was searched for its words only.
- That "nothing lost" in §13 holds on the cloud host: it rests on the person's transcripts being there for a rebuild.
- That a human turn is always one typed line: the stamp takes all the human's lines of the turn.
- That a scripted human can sit at a table with a live Narrator for E4 and E5: `scripted.rs` has scripted humans; I did not check that pairing.
- E0's pair and the counts in §2a are from my read of v0.1; the two recorded games were not read again for this draft.
- That the second sample line in §13 is a line a player typed: it is built from the bible's reference narration ("the tribute collectors", "my collectors"), not from a transcript.
- No run was read for this page. Whether the Narrator makes the mark is E4's question, not an assumption.
