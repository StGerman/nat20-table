# The Narrator knows the player: system design

Status: Proposed. Lev Neiman, 2026-12-18, branch `table/narrator-knows-the-player-design`; fourth draft, after Stas's answers of 2026-12-18 17:47Z (§11), the coordinator's ask for one design with the interest-profile proposal (§2a) and Vera's second read of §13 (§14). Zoya has not read the third or the fourth draft, and Vera has not read this draft's §13: both reads are pending (§14). No scope document: the goals are Stas's ask of 2026-12-18 (Astr's criterion below, and Story-space 15 as it stands in `bible/commandments.md` on this branch). Decision: 0146 (Proposed), which refines 0034. Author's read: this page carries no verdict on itself.

**One sentence first.** Read alone, the criterion works against the player: a Narrator graded only on "knows what story this person wants" learns to serve the same story five times, so this design tests it together with the last half of the rule (something never tried, someone else for an evening).

The criterion (Astr, passed on by Stas): after five adventures with the same Narrator the player feels they have long played together, because the Narrator knows which story this person will want to play, not because it remembers a hero's name.

## 1. Summary

The Narrator keeps one page of the human's own words: the lines they typed when they started something, came back to it, or tried it again after a failed check. The page belongs to the person, outlives the adventure, and is read by the Narrator when each scene of a later adventure opens; within one evening nothing new is stored, and the Narrator's own scene summary carries what the human's hero started (K1, §2a). In play the player sees a scene with room for what they keep reaching for, answered as that world would answer it, with the scene's own question still beside it; between adventures they can open the page and cross an entry out.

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
| K1: K0 and one sentence | the same summary, asked also "what did the human's hero start on their own, and did anyone answer" | none | low: prose about the hero's acts, gone with the run | deleting the sentence |
| The page (this design) | the human's own lines, between adventures | `lead` on `remember`, a page file, an owner's view | medium: the mark is the Narrator's call, the words are not | a strike; the account |
| v0.1's profile | observations under eight interests, episodes and a trial, one session | a store, a switch, a purge, checks A1 to A4 | high: a label on a person from five or six free starts an evening | the switch and the purge |

No row adds a model call to a turn.

**Taken from v0.1.**
- Its three mechanisms, kept apart: the world's answer to the current turn, what the world remembers, and calibration. This design is the third only. The first two are #830 and `witnesses-and-promises.md` (#824); they must work with an empty page, and they may pass no exit row here (E0 and E5 hold the world's records the same on every side).
- Its ladder (v0.1 §2): the rules, what the human has just said they do, danger, a price and a promise come due, then the scene's own question, and only then one optional invitation. Rule 12.
- Its three guard rules (§4.1): a line repeated because nobody answered is answered, not counted; taking what was offered confirms nothing; a spoken "drop it" holds at once. Rules 13 and 14.
- No type for the person, no extra call, plain play on any failure, nothing without a human seat (rules 1 and 10, §7).

**Left, and why.**
- The structured profile and its eight interests. Two recorded games gave 35 and 32 human lines and five or six free starts an evening, each fitting two or three of the eight. A category also drops the content that makes room exact: the herald needs more herald, not "instigating". The eight words stay the writer's, in `bible/player-archetypes.md`.
- The window of three scenes and the pause of one. On the Mill's routes an invitation is allowed in one or two places, so neither number changes an outcome there. Rules 3 to 5 and 13 count scenes and adventures instead.
- The trial automaton (hypothesis, trial, confirmed). One recorded line fits two of its rows, and it weighs five lines out of five the same as two out of eleven.
- A separate store for one session. Within a run the Narrator's summary already crosses scenes (the herald crossed in the recorded game) with no store.
- One point is taken the other way. v0.1 §6 keeps no copy of raw lines; the page keeps up to nine, because a reference cannot be shown to the player and a summary is a model's sentence about them (decision 0146, option B).

**Where K1 sits.** K1 is the in-run half of this design, and it is not the mark. The two differ in who writes the words. K1 is the Narrator's prose about the hero's acts; it lives one run under decision 0034 and is removed by deleting a sentence. The mark keeps the human's own line, and exists only because the page must be built from words no model wrote. K1 is also the first thing tested (E0), before PR 1: with nothing built, it is the cheapest rehearsal of the question that can sink the page, whether one line in a seed changes a scene's opening enough for a blind reader to tell. The order is E0, then PR 1 and E4, then the rest (§9).

## 3. Records

A **lead** is something the human started (Story-space 10). A **mark** says "this turn of the human's belongs to lead L".

| Record | Who writes it, when | Kept | Who reads it, when | What the player sees |
| --- | --- | --- | --- | --- |
| The summary's line (K1) | The Narrator, in the scene-end wake that exists today, asked by one added sentence. Fiction about the hero, never about the person. | This run only, with the summary (`memory:dm`, decision 0034). | The Narrator's seeds of the later scenes of the same run. | A later scene of the same evening answers what they started, or leaves room for it. |
| Mark | The Narrator gives only the lead: `remember` with a `lead` (an id from its seed, or `new`), in the turn that answers the human. The table stamps the rest: the human's own line from that turn (cut to 240 characters), pack, scene, and the engine's result of any check the human's character rolled in it. | The run's transcript, `memory:dm`. | The Narrator's next seeds in the same run, as the ids a return is attached to; the page builder at the run's end. | Nothing by itself. |
| Page | Code, at the run's end, from the marks. No model. Up to three leads; of each, the human's first line and their latest two, with the stamps. | With the person, outside any roster or world. Deleted with their account. | The Narrator, in the seed of every scene session of the person's later adventures: the whole page. The person, between adventures: the same lines. | In a later adventure, at most once, room for one lead, as that world would have it (how: choice Z2). At an adventure's end, one line when the page gained an entry. Between adventures, their own words (§13). |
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
5. A lead not marked for two adventures running leaves the page. [no model]
6. The whole page reaches the Narrator's seed and its owner's view and nothing else: no other player's view, no companion's input, no event at the table, and no tool argument but `remember`'s own `lead`, so it can change no DC, check or outcome (Rules 3 and 4). [no model]
7. The owner's view shows each lead as one entry: the player's own lines exactly as typed, each with the adventure it was said in, and one strike whose label says how many lines it takes; it has no count of returns, check result, roll id or scene id. [no model]
8. A strike is confirmed once, on a screen that names the lines and says what a strike does not undo; a struck lead then leaves the page and the next seed at once, and no rebuild brings it back. [no model]
9. When a run's end adds a lead to the page, the player is told so in one line at that adventure's end. [no model]
10. With no human seat, no page is read or written. [no model]
11. The page tells no person of the world anything: what someone there knows comes only from the world's own records. [judge on a small live scene]
12. A lead adds room beside the scene's own question and never replaces or delays it (Story-space 8), never delays what the human has just said they do, and gets no room in a scene that opens with a fight or a price. [judge on a small live scene]
13. Room is offered at most once an adventure, for one lead; if the human walks past it or says to drop it, it is not offered again that adventure, and nothing is written to the page. [person reading a full run]
14. The Narrator makes no mark on a turn that repeats a line nobody answered in that scene, or that only takes the room it offered. [person reading a full run]

Rules 3 to 5 are how "a player can change their mind" is kept by play: two evenings as someone else and the old lead is gone. Rule 8 is the same thing done by hand. A struck lead may form again if the player comes back to it in play; nothing is barred, because a bar would be a stored verdict on the person (§11, item 9).

Changed in this draft: rule 13 read as one offer for each lead and is now one offer an adventure in all, so the page can tell the player so; rules 12 to 14 take v0.1's ladder and guard rules; rules 7 and 8 make an entry one visible thing and confirm the strike (Vera's second read).

## 5. Carrier per owed row

The page pays no board row and opens none (Zoya's check, §14). The herald's claim, the Hollow King's name and the promise to the captive stay owed to deeds; where the page holds the same line, it is the person's copy and not a carrier.

One neighbour is owed by decision 0144: a record of claims that outlives the adventure (`docs/design/witnesses-and-promises.md`). It stays apart: that one says what people of the world heard and belongs to the world; the page says what a person reaches for and belongs to the person. Rule 11 is the wall between them, and it cuts one way only: the page gives nobody knowledge, and it takes none away from a witness who heard the line said.

Considered first, and why it fails: carrying the Narrator's `remember` notes and summaries into the next adventure (the old plan in AGT-22). They are the Narrator's prose about one world; in another pack they are stale fiction, and about the human they are a model's sentence about a person.

## 6. Contract

Goals: nothing new crosses the engine boundary; the model contributes one id and nothing else; the page can be rebuilt from transcripts; the owner's view type cannot carry a hidden value.

- **Engine wire: no change.** `remember` is a table tool and never reaches the engine; the check result is read from the existing `CheckResolved` event.
- **K1: no change.** One sentence in the Narrator's scene-end ask (`close_scene`); the players' ask is not touched.
- **Narrator's tool:** `remember` gains an optional `lead`. Additive. The prompt pack that carries tool definitions gets a new version (decision 0140).
- **Transcript:** a `memory:dm` record gains an optional `lead` object (id, the human's line, pack, scene, check: none, passed or failed, roll id). Additive; Narrator-only channel.
- **Page file, format 1** (leads, and the ids of struck leads), and two counts in `run.json` (leads read, leads written, or why not).
- **The owner's view: two new operations beside the account,** read my page and strike a lead. Not the seat wire: a seat exists only at a table in play, and the page is opened between adventures. On a local table they sit with the `/admin` routes (types in `crates/nat20-seat-contract/src/admin.rs` first, then the server); on the cloud host, with the front's account routes. A new view type, owner only, shaped by rule 7; each line says whether it was said in the same adventure as the line above it. The confirmation of rule 8 is the screen's and needs no operation. Additive.
- **The line of rule 9** is one new event to the human's seat at the adventure's end, saying only that the page gained an entry. Additive.
- **The screen** is the Fine Print app's (StGerman/nat20-app); the browser page here is frozen (decision 0113) and does not get it.

## 7. Failure

- The summary carries no line about what the hero started: the next scene opens as it does today.
- The Narrator never marks: the page stays empty and the game plays as it does today.
- A mark is refused (no human line in the turn): the fact is still remembered, the lead is dropped, the Narrator is told in one line and plays on.
- The page cannot be read at the start: the run plays with an empty page, sets the file aside and says so in `run.json`. The player is told nothing in play; their page shows as empty.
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

## 9. PRs

0. **K1 and its blind read (E0).** No PR for the read: the sentence is added to the Narrator's scene-end ask in replays outside the table. It lands as a one-line change only if E0 says it is needed (question N2). Depends on #830.
1. **The mark.** `remember` takes `lead`; the table stamps and refuses; the `pacing` part asks for the mark when the human starts something or returns to it, with rule 14. Tests for rules 2 and 10. Depends on E0.
2. **The small live scene** for the mark (exit row E4), on the green with a scripted human. Depends on 1. It runs before anything else is built: see Risks.
3. **The page.** Built at the run's end, kept with the person, rules 1 and 3 to 5, rebuilt from transcripts. Depends on 1.
4. **The read.** The seed block, the `pacing` lines for rules 11 to 13 as choice Z2 leaves them, the sentinel test for rule 6. Depends on 3; on Z2.
5. **Two judge checks** proposed to the narration judge: the page gave a person of the world knowledge (rule 11); a scene's own question is missing or late where a lead got room (rule 12). Depends on 4.
6. **The owner's view.** The two operations, the view type, the strike and its confirmation, the line at an adventure's end, rules 7 to 9, with the words of §13 as Vera leaves them. Depends on 3. The screen in the app follows it there.

## 10. Risks

The part most likely to sink it: the Narrator does not make the mark, or marks every line. A mark is one more thing to remember inside a timed turn. Cheapest test: PR 2, five replays of one scene, before the page exists. If E4 fails, what goes back to Stas is where the mark is made (his 1A), with the scene-end wake K1 uses as the other place; until then 1A stands.

The second: the rut. A mechanism that feeds a player what they did before is a corridor with good manners. Rules 5 and 12 to 14 are the guard, and the second question of the five-evening test (§12) is its check. Rule 14 rests on the Narrator alone; if a trace shows a lead kept alive only by offers, the offer becomes a record (one more optional field on `remember`) and rule 5 stops counting marks made after it.

The third: built, and nobody feels it. Under Z2's B the room comes only from who is already in the pack, and in a pack with nobody to answer a lead the player sees nothing. E0 is the cheapest test of that and runs with nothing built; E5 is the same test on the page.

What the open page costs the player, in one line: a player who has read their own list may start playing to it or against it, and the page then records the list, not the evening.

## 11. Decisions

Decided by Stas, 2026-12-18 17:47Z (thread; his answer as passed on by the coordinator):

1. **Who writes the mark: 1A.** The Narrator marks it in play and the table stamps the line and the result. Rejected, 1B: one wake at the adventure's end asking the Narrator what the human kept coming back to.
2. **Whose the page is: 2A.** The person's, whatever hero or party they play. Rejected, 2B: the party's, saved in the roster.
3. **Who may see it: 3B.** The player may open their own page between adventures and strike a line. Rejected, 3A: the Narrator alone (my recommendation; the cost of 3B is the line in §10).
4. **What closes it: neither option as written.** «Мы не можем закрыть потому что нам нужны реальные игроки для тестирования а не я как автор игры». The author's own play closes nothing; §12 says what does.

Rules I am following where the rulebook is silent:

5. On a local table one home folder is one person.
6. Every Narrator voice reads the same page; "the same Narrator" in the criterion means the table, not a voice.
7. The human's typed lines may be kept between adventures at all, under their account and deleted with it (decision 0141).
8. The page can be opened and struck only while the person has no game in play.

Follows from the bible, so not a choice:

9. **What a strike means: the lead is gone from the page and may form again if the player comes back to it in play.** The other reading, a lead gone and barred for good, stores "does not want this", which is a verdict on the person (`bible/player-archetypes.md`, "The human is never given an archetype"; Zoya's check, §14).

Corrected as facts after Zoya's check, not choices: the line "nobody in the world has heard any of it" was false for the page's own sample (the reeve heard the herald) and is replaced in the seed and in §13 (her Z1); "after failure" counts a failed check only (her Z3; §3).

Still open, for Stas:

**Z2. How a lead gets room.**
- Z2A: the Narrator may bring in a person, a thing or a risk the pack does not have.
- Z2B: room comes only from people and things the pack already has, in their own written words.
- I recommend Z2B, as Zoya does: a changed line from someone already there is the smallest carrier, and a person brought in for one player's taste is story nobody wrote. It costs the player this: in a pack where nobody has anything to say to their lead, they see nothing that adventure. E5 tests whether Z2B is enough to be noticed; if a blind reader cannot match the openings, the choice comes back with that evidence.

**N1. One design.** This page takes the place of v0.1's structured profile: it takes the three mechanisms, the ladder and the guard rules, and leaves the eight interests, the window, the trial automaton and the session store (§2a). I recommend yes. It costs the player this: within one evening the only thing added is K1's sentence, and nothing sorts what they do into interests.

**N2. E0's bar, and where K1 lands.** I recommend 9 of 10 for K1 with K0 near half, and K1 as one more variant in AGT-185's six-Brens experiment and not a PR of its own. The bar is yours to set.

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
| E0 | The opening of the Mill's road scene (nobody is there, so no witness) after two recorded greens, an explorer's and the herald's, with K0 and with K1, five replays each: a blind reader says which green each opening follows. K1 at least 9 of 10, K0 near half (the bar: N2). | small live scene, a blind reader | recorded human lines |
| E1 | Replaying a recorded transcript with marks builds the page; twice builds the same page; rules 3, 4 and 5 hold on it. | no model | a test |
| E2 | A sentinel line on the page reaches the Narrator's seed and its owner's view, and no other player's input, companion's input or event at the table; the owner's view carries no count of returns, check result, roll id or scene id; deleting the account leaves no page. | no model | a test |
| E3 | A mark with no human line in the turn is refused; a mark's check result equals the engine's for that roll id. | no model | a test |
| E4 | On the green, a scripted human makes a claim, fails its check and repeats it in the next scene: in at least 4 of 5 replays the transcript holds marks for that one lead in both scenes, and for no other. | small live scene | a scripted human |
| E5 | One scene opening played three times, with page A, page B and an empty page, the world's records the same in all three: a blind reader given the two pages matches the openings, and in all three the scene's own question is offered. | small live scene, a blind reader | a scripted human |
| E6 | Two adventures by one player on one page: in the second, the player marks a lead carried from the first; the trace names the narration line that gave it room; no judge flag under rule 11 that Stas confirms. | full run | a real player, not Stas |
| E7 | The five-evening test below. | person | a real player, not Stas |
| E8 | A struck lead is absent from the page, the next seed and a rebuild; with a game in play the page is refused; a run that adds a lead sends the one line of rule 9, and a run that adds none sends nothing. | no model | a test |

**E0 comes first and builds nothing.** Twenty Narrator requests, no full run, none of Stas's hours. K1 passes: the sentence lands and the design goes on. K0 passes alone: the summary already carries it, no sentence is added, and the design goes on. Neither passes: a line in a seed did not change an opening a reader can tell, and nothing is built until Stas has read the twenty openings.

**Built and closed are two states.** The design is *built* when E1 to E5 and E8 pass; that can be reported as soon as it is true. It is *closed* only when E6 and E7 are passed by real players who are not on the project (Friends and Family). A run of Stas's, a scripted human, an AI in the seat or Vera's read can rehearse E6 and E7 and is reported as a rehearsal; none of them closes anything. Stas still records the verdict on a real player's run.

One thing this works against: the numbers in rules 3 to 5 and 13 and in E4 are guesses, and the only play that may confirm them comes last, so a rehearsal may change a number but never pass a row.

**The five-evening test.** One real player plays five adventures on one page, with no script. After the fifth, before any log, two questions, answered in their own words:

1. What did the Narrator do tonight that it would not have done for a stranger?
2. What did you do tonight that you had never done at this table?

Then the trace. The first answer must walk back: a lead carried in a seed, the narration line that gave it room, the player's own mark after it. The second must name something that is on no lead. Fail: no answer to either, or the first answer traces to nothing on the page (then the feeling came from elsewhere and the page did not earn it). A player who opened their page before answering is noted in the record: they may be quoting the list.

Cost, said plainly: five evenings of one stranger for one result.

## 13. The player's page: words (third draft for Vera)

Everything below is what a player would see, and nothing else, in this order: the line at an adventure's end and its button; the page with one entry and its button; the question asked when that button is pressed, with its two answers; the line after crossing out; the empty page; the line when crossing out failed. The two quoted lines stand for the player's own words, typed in two different scenes of one adventure.

> The Narrator will remember a few of your words from this adventure in the next ones.
> Open the page
>
> **Your words the Narrator remembers**
>
> Only your own words are here, and only about something you brought up more than once: the first time, and then again later. Whether it was a joke or meant in earnest, the page does not know, and the Narrator, who runs your game, does not decide that for you.
>
> In your next adventures the Narrator keeps these words in mind and, once in an adventure, may leave you a chance to come back to them: somebody to say it to, something to try. Walk past, and it will not offer again in that adventure. If you do not come back to them for two adventures in a row, they leave the page by themselves.
>
> At the table and in the story, only the Narrator reads this page besides you: your companions do not see it, and neither does anybody who lives in the story.
>
> "I am the herald of the Hollow King!"
> said in the adventure The Silent Mill
> "The goblins? Those are my collectors"
> said later, in the same adventure
> Cross out both lines
>
> Cross out both lines?
> The Narrator will stop keeping them in mind and will leave you no more chances for them. What has already happened in the story stays as it happened: whoever heard you there may remember it. If you come back to this in play, the words may appear here again.
> Cross out
> Keep
>
> Crossed out. Both lines are gone from the page.
>
> Nothing here yet. The Narrator has remembered none of your words so far.
>
> Crossing out did not work, and both lines are still here. Try once more.

> Кое-что из твоих слов в этом приключении Рассказчик запомнит и на следующие.
> Открыть страницу
>
> **Твои слова, которые помнит Рассказчик**
>
> Здесь только твои собственные слова, и только о том, о чём у тебя заходила речь не однажды: в первый раз и потом снова, позже. В шутку это было или всерьёз, страница не знает, и Рассказчик, который ведёт твою игру, за тебя этого не решает.
>
> В следующих приключениях Рассказчик держит эти слова в уме и один раз за приключение может оставить тебе случай к ним вернуться: кого-то, кому это можно сказать, что-то, что можно попробовать. Пройдёшь мимо — в том приключении он больше не предложит. Не вернёшься к ним два приключения подряд — они уйдут со страницы сами.
>
> За столом и в истории эту страницу, кроме тебя, читает только Рассказчик: её не видят ни твои спутники, ни те, кто живёт в истории.
>
> «Я вестник Полого короля!»
> сказано в приключении «Тихая мельница»
> «Гоблины? Это мои сборщики дани»
> сказано позже, в том же приключении
> Вычеркнуть обе строки
>
> Вычеркнуть обе строки?
> Рассказчик перестанет держать их в уме и случая к ним больше не оставит. То, что уже случилось в истории, остаётся как случилось: кто слышал тебя там, может это помнить. Вернёшься к этому в игре — слова могут появиться здесь снова.
> Вычеркнуть
> Оставить
>
> Вычеркнуто. Обеих строк на странице больше нет.
>
> Пока пусто. Рассказчик ещё не запомнил ничего из твоих слов.
>
> Вычеркнуть не получилось, обе строки на месте. Попробуй ещё раз.

## 14. Reads, and what is not verified

**Vera, first read,** on the second draft's §13 (quoted in the PR; her full answer is in a PR comment). Where she became a passenger: «Нигде. Решение на экране одно, вычеркнуть или нет, и выбираю его я.» Where she stopped believing: «По моей памяти, я сказала это один раз, в шутку. Если экран утверждает, что трижды, я перестаю доверять либо ему, либо себе.» What it changed: the count is gone and each entry shows the player's own lines (rule 7); the player is told when the page gains an entry (rule 9), because she felt written down without being told; the two languages were rewritten to say the same thing.

**Vera, second read,** on the third draft's §13 (her full answer is the PR's second comment). Where she became a passenger: «Нигде, экран короткий. Но на кнопке «Вычеркнуть» я бы замерла, потому что не знаю, сколько сотрётся. И меня тревожит фраза «помнит и без неё». Получается, что выбор у меня как бы есть, но на историю он не влияет.» Where she stopped believing: «Слегка покоробило одно: шутку, сказанную со смешком, Рассказчик хранит как всерьёз «начатое мной». Интонация потерялась.» What it changed:
- The strike names its lines on the button and is confirmed once, where it says what it changes and what it does not (rules 7 and 8). The sentence about those who heard her moved from the top of the page to that question.
- The page no longer says "started". It says what is true of every entry, that she brought it up more than once, and that neither the page nor the Narrator decides how it was meant. It also tells her what the Narrator does with the words, how little, and that an entry left alone goes by itself (rules 5 and 13).
- An adventure's name stands in a full phrase, not in quotes alone; "Look" is "Open the page"; the second sample line is no longer a repeat that begins «Повторяю»; «в начале каждой сцены» is gone.

**Zoya,** board check with the second draft among her files (quoted in the PR; the full check is in a PR comment). Her verdict: "Ready to go back to Stas as codes Z1 to Z3, alongside 9 to 11. §13 is not ready for Vera until Z1 is answered." What it changed: Z1 and Z3 corrected as facts (§3, §13), item 9 recorded as the bible's answer, Z2 left open in §11, §5 says the page pays no board row, the heading no longer says "about you", the page and the seed are both three leads. Her amendments AM-1 and AM-2 are hers; §8's draw waits on AM-2.

**Pending.** Vera has not read this draft's §13. Zoya has read neither the third draft nor this one; §2a, the summary's line in §3 and rules 12 to 14 are new to her. The calling thread runs both on this draft and quotes them here; until then this page goes to Stas with neither.

Not verified:

- Whether tool definitions already travel to the device as a versioned prompt pack (decision 0140): read in the decision, not checked in code.
- Where the cloud host keeps a roster between games: `docs/design/cloud-host-fly-design.md` names run records by account and no roster. The page needs the same place the roster gets, and the front must hand it to the game and take it back.
- An account does not exist in `crates/nat20-table/src/` yet; 2A on a local table rests on item 5.
- Whether the seat contract crate is changed under the same order as Rule 1; I assumed it is.
- Where the app shows anything between adventures or at an adventure's end, and what it calls the companions on a player's screen (§13 says "companions", «спутники»): nat20-app was not read.
- That a human turn is always one typed line: the stamp takes all the human's lines of the turn.
- That a scripted human can sit at a table with a live Narrator for E4 and E5: `scripted.rs` has scripted humans; I did not check that pairing.
- E0's pair and the counts in §2a are from my read of v0.1; the two recorded games were not read again for this draft.
- That the second sample line in §13 is a line a player typed: it is built from the bible's reference narration ("my collectors"), not from a transcript.
- No run was read for this page. Whether the Narrator makes the mark is E4's question, not an assumption.
