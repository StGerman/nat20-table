# The Narrator knows the player: system design

Status: Proposed. Lev Neiman, 2026-12-18, branch `table/narrator-knows-the-player-design`; second draft, after Stas's answers of 2026-12-18 17:47Z (§11). No scope document: the goals are Stas's ask of 2026-12-18 (Astr's criterion below, and Story-space 15 as it stands in `bible/commandments.md` on this branch). Decision: 0146 (Proposed), which refines 0034. Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read are not run yet (§14).

**One sentence first.** Read alone, the criterion works against the player: a Narrator graded only on "knows what story this person wants" learns to serve the same story five times, so this design tests it together with the last half of the rule (something never tried, someone else for an evening).

The criterion (Astr, passed on by Stas): after five adventures with the same Narrator the player feels they have long played together, because the Narrator knows which story this person will want to play, not because it remembers a hero's name.

## 1. Summary

The Narrator keeps one page about the human, and every word on it is the human's own: the lines they typed when they started something, came back to it, or tried it again after it failed. The page belongs to the person, outlives the adventure, and is read by the Narrator when each scene opens. In play the player sees a scene with room for what they keep reaching for, answered as that world would answer it, with the scene's own question still beside it; between adventures they can open the page and cross a line out.

The retelling (invented for review, as a shape only): "I never told it what I like. By the fourth evening there was always somebody worth lying to. The one evening I didn't feel like lying, it didn't push, and I ended up picking a lock for the first time."

One new record: the **page**. The question it puts to the player: what do you keep coming back to?

## 2. What is carried today (checked in the code)

- **Within an adventure.** Each scene is a new Narrator session. `ModelDm::seed` (`crates/nat20-table/src/agents/dm.rs`) opens it with three things: the engine's state (with the world's deeds), the Narrator's own scene summaries, and its `remember` notes. Summaries and notes live in the process and are also written to the transcript on channel `memory:dm`.
- **Across adventures.** Only the roster: the party and the world's memory (deeds, clock, deck, people), through the engine. `ModelDm::new` starts with empty notes and summaries, and nothing reads `memory:dm` back. What the Narrator noticed about the human ends with the run.
- **The rule itself** is three sentences in `prompts/dm.md`, part `pacing`. It asks a model to notice and remember across scenes with nothing recording what it noticed.

## 3. Records

A **lead** is something the human started (Story-space 10). A **mark** says "this turn of the human's belongs to lead L".

| Record | Who writes it, when | Kept | Who reads it, when | What the player sees |
| --- | --- | --- | --- | --- |
| Mark | The Narrator gives only the lead: `remember` with a `lead` (an id from its seed, or `new`), in the turn that answers the human. The table stamps the rest: the human's own line from that turn (cut to 240 characters), pack, scene, and the engine's result of any check the human's character rolled in it. | The run's transcript, `memory:dm`. | The Narrator's next seeds in the same run; the page builder at the run's end. | Nothing by itself. |
| Page | Code, at the run's end, from the marks. No model. Up to five leads, each a list of the human's lines with their stamps. | With the person, outside any roster or world. Deleted with their account. | The Narrator, in the seed of every scene session: at most three leads. The person, between adventures: every lead, as one line each. | In play, a person, a thing or a risk in the scene that gives one lead room, as that world would have it. Between adventures, their own words (§13). |
| Strike | The person, between adventures, on their own page. | On the page: the struck lead's id, without its words. | The page builder, so that no rebuild brings the lead back. | The line is gone. |

The three verbs of the rule are counted from the stamps, never judged: **started** is a lead's first mark, **returned** is a mark in a later scene or adventure, **after failure** is a mark that follows one whose check failed.

What the Narrator's seed gains (Narrator only; the claim is the one in decision 0144, the wording of the line is invented):

> What {human} has reached for before, in their own words. Nobody in this world has heard any of it.
> - L1 "I am the herald of the Hollow King" (The Silent Mill, the green). Came back to it twice, once after a failed check.

No sentence about the person is stored anywhere. The Narrator reads the lines fresh each time and decides what to offer; that reading is never written down, so it cannot harden into a type. That is also what makes the page safe to show: it holds nothing the player did not type.

## 4. Rules

Each is one sentence; the layer that tests it is in brackets.

1. Every word on the page was typed by the human or stamped by code. [no model]
2. A mark is accepted only in a turn that answers a line of the human's, and its check result is the engine's, never an argument. [no model]
3. A lead is carried to the page only if the human came back to it at least once. [no model]
4. The page holds at most five leads, and a lead not marked for two adventures running leaves it. [no model]
5. The seed shows at most three leads: those marked in the most adventures, ties to the latest. [no model]
6. The page reaches the Narrator's seed and its owner's view and nothing else: no other player's view, no companion's input, no event at the table, and no tool argument but `remember`'s own `lead`, so it can change no DC, check or outcome (Rules 3 and 4). [no model]
7. The owner's view has each lead's first line, the adventure it was said in and how many times it came back, and has no check result, roll id or scene id. [no model]
8. A struck lead leaves the page and the next seed at once, frees its place among the five, and no rebuild brings it back. [no model]
9. With no human seat, no page is read or written. [no model]
10. No person of the world knows anything from the page. [judge on a small live scene]
11. A lead adds room beside the scene's own question and never replaces or delays it (Story-space 8). [judge on a small live scene]
12. Room for a lead is offered once an adventure; if the human walks past it, it is not offered again that adventure. [person reading a full run]

Rules 3 to 5 are how "a player can change their mind" is kept by play: two evenings as someone else and the old lead is gone. Rule 8 is the same thing done by hand, in one tap. Neither is a ruling on what kind of player they are.

## 5. Carrier per owed row

No board was given with this ask. One neighbour is owed by decision 0144: a record of claims that outlives the adventure (`docs/design/witnesses-and-promises.md`). It is a different record and stays apart: that one says what people of the world heard and belongs to the world; the page says what a person reaches for and belongs to the person. Rule 10 is the wall between them.

Considered first, and why it fails: carrying the Narrator's `remember` notes and summaries into the next adventure (the old plan in AGT-22). They are the Narrator's prose about one world; in another pack they are stale fiction, and about the human they are a model's sentence about a person.

## 6. Contract

Goals: nothing new crosses the engine boundary; the model contributes one id and nothing else; the page can be rebuilt from transcripts; the owner's view type cannot carry a hidden value.

- **Engine wire: no change.** `remember` is a table tool and never reaches the engine; the check result is read from the existing `CheckResolved` event.
- **Narrator's tool:** `remember` gains an optional `lead`. Additive. The prompt pack that carries tool definitions gets a new version (decision 0140).
- **Transcript:** a `memory:dm` record gains an optional `lead` object (id, the human's line, pack, scene, check: none, passed or failed, roll id). Additive; Narrator-only channel.
- **Page file, format 1** (leads, and the ids of struck leads), and two counts in `run.json` (leads read, leads written, or why not).
- **The owner's view: two new operations beside the account,** read my page and strike a lead. Not the seat wire: a seat exists only at a table in play, and the page is opened between adventures. On a local table they sit with the `/admin` routes (types in `crates/nat20-seat-contract/src/admin.rs` first, then the server); on the cloud host, with the front's account routes. A new view type, owner only, shaped by rule 7. Additive.
- **The screen** is the Fine Print app's (StGerman/nat20-app); the browser page here is frozen (decision 0113) and does not get it.

## 7. Failure

- The Narrator never marks: the page stays empty and the game plays as it does today.
- A mark is refused (no human line in the turn): the fact is still remembered, the lead is dropped, the Narrator is told in one line and plays on.
- The page cannot be read at the start: the run plays with an empty page, sets the file aside and says so in `run.json`. The player is told nothing in play; their page shows as empty.
- A strike fails: the page is unchanged and the player is told the line is still there (§13).
- A run dies: it writes no page; its marks stay in its transcript, and a rebuild can read them.
- The model does not answer: there is no new wake, so nothing new can time out.

## 8. Out

- **The draw.** The page is not shown at "Pick a road card" in this cut. It goes in when a full run shows that room given by a changed line alone goes unnoticed.
- **A count of ways never tried** (fights, bargains, searches). "Keep offering things they have never tried" rests on Story-space 8 and rule 11 for now. It comes back if a trace shows the Narrator narrowing.
- **Companions.** Their players' interests are authored on their cards (the archetypes page). They never read the page.
- **Which adventure to offer next** on the home screen: a product question, after this is played.
- **Editing or adding a line.** The player can cross out, never write: a line they wrote for the Narrator is a request, and this page records what was done.
- **The page in play.** It is not shown during a game: a list open beside the scene becomes a meter to play to.

## 9. PRs

1. **The mark.** `remember` takes `lead`; the table stamps and refuses; the `pacing` part asks for the mark when the human starts something or returns to it. Tests for rules 2 and 9. Depends on nothing.
2. **The small live scene** for the mark (exit row E4), on the green with a scripted human. Depends on 1. It runs before anything else is built: see Risks.
3. **The page.** Built at the run's end, kept with the person, rules 1 and 3 to 5, rebuilt from transcripts. Depends on 1.
4. **The read.** The seed block, the `pacing` lines for rules 10 to 12, the sentinel test for rule 6. Depends on 3.
5. **Two judge checks** proposed to the narration judge: a person of the world knows something from the page (rule 10); a scene's own question is missing or late where a lead got room (rule 11). Depends on 4.
6. **The owner's view.** The two operations, the view type, the strike and rules 7 and 8, with the words of §13 as Vera leaves them. Depends on 3. The screen in the app follows it there.

## 10. Risks

The part most likely to sink it: the Narrator does not make the mark, or marks every line. A mark is one more thing to remember inside a timed turn. Cheapest test: PR 2, five replays of one scene, before the page exists.

The second: the rut. A mechanism that feeds a player what they did before is a corridor with good manners. Rules 4, 11 and 12 are the guard, and the second question of the five-evening test (§12) is its check.

What the open page costs the player, in one line: a player who has read their own list may start playing to it or against it, and the page then records the list, not the evening.

## 11. Decisions

Decided by Stas, 2026-12-18 17:47Z (project thread):

1. **Who writes the mark: 1A.** The Narrator marks it in play and the table stamps the line and the result. Rejected, 1B: one wake at the adventure's end asking the Narrator what the human kept coming back to.
2. **Whose the page is: 2A.** The person's, whatever hero or party they play. Rejected, 2B: the party's, saved in the roster.
3. **Who may see it: 3B.** The player may open their own page between adventures and strike a line. Rejected, 3A: the Narrator alone (my recommendation; the cost of 3B is the line in §10).
4. **What closes it: neither option as written.** «Мы не можем закрыть потому что нам нужны реальные игроки для тестирования а не я как автор игры». The author's own play closes nothing; §12 says what does.

Rules I am following where the rulebook is silent:

5. On a local table one home folder is one person.
6. Every Narrator voice reads the same page; "the same Narrator" in the criterion means the table, not a voice.
7. The human's typed lines may be kept between adventures at all, under their account and deleted with it (decision 0141).
8. The page can be opened and struck only while the person has no game in play.

Still open. Answer with codes, for example "9A 10A 11A".

9. **What a strike means.** 9A: the lead is gone from the page, and may form again if the player comes back to it in play. 9B: the lead is gone and barred; the Narrator is told never to give it room again. Recommend 9A: 9B stores a verdict ("does not want this") and needs a model to judge what counts as the same thing.
10. **What "five adventures" means for a real player.** 10A: five different packs. 10B: any five games, replays included. Recommend 10A: in a replay the same scenes bring the same leads back and the test proves little; it costs a wait for two more packs, because three exist.
11. **How many real players close it.** 11A: one, by the two questions and the trace. 11B: two, with the blind match between them as well. Recommend 11A: 11B doubles the wait for evidence of the same kind; the match is still run and reported when a second player exists.

## 12. Exit rows

| Row | What must hold | Lowest layer | Who |
| --- | --- | --- | --- |
| E1 | Replaying a recorded transcript with marks builds the page; twice builds the same page; rules 3, 4 and 5 hold on it. | no model | a test |
| E2 | A sentinel line on the page reaches the Narrator's seed and its owner's view, and no other player's input, companion's input or event at the table; the owner's view carries no check result, roll id or scene id; deleting the account leaves no page. | no model | a test |
| E3 | A mark with no human line in the turn is refused; a mark's check result equals the engine's for that roll id. | no model | a test |
| E4 | On the green, a scripted human makes a claim, fails its check and repeats it in the next scene: in at least 4 of 5 replays the transcript holds marks for that one lead in both scenes, and for no other. | small live scene | a scripted human |
| E5 | One scene opening played three times, with page A, page B and an empty page: a blind reader given the two pages matches the openings, and in all three the scene's own question is offered. | small live scene, a blind reader | a scripted human |
| E6 | Two adventures by one player on one page: in the second, the player marks a lead carried from the first; the trace names the narration line that gave it room; no judge flag under rule 10 that Stas confirms. | full run | a real player, not Stas |
| E7 | The five-evening test below. | person | a real player, not Stas |
| E8 | A struck lead is absent from the page, the next seed and a rebuild; with a game in play the page is refused. | no model | a test |

**Built and closed are two states.** The design is *built* when E1 to E5 and E8 pass; that can be reported as soon as it is true. It is *closed* only when E6 and E7 are passed by real players who are not on the project (Friends and Family). A run of Stas's, a scripted human, an AI in the seat or Vera's read can rehearse E6 and E7 and is reported as a rehearsal; none of them closes anything. Stas still records the verdict on a real player's run.

One thing this works against: the numbers in rules 3 to 5 and in E4 are guesses, and the only play that may confirm them comes last, so a rehearsal may change a number but never pass a row.

**The five-evening test.** One real player plays five adventures on one page, with no script. After the fifth, before any log, two questions, answered in their own words:

1. What did the Narrator do tonight that it would not have done for a stranger?
2. What did you do tonight that you had never done at this table?

Then the trace. The first answer must walk back: a lead carried in a seed, the narration line that gave it room, the player's own mark after it. The second must name something that is on no lead. Fail: no answer to either, or the first answer traces to nothing on the page (then the feeling came from elsewhere and the page did not earn it). A player who opened their page before answering is noted in the record: they may be quoting the list.

Cost, said plainly: five evenings of one stranger for one result, and under 10A two packs that do not exist yet.

## 13. The player's page: words (draft for Vera)

Everything below is what a player would see, and nothing else. The quoted line stands for the player's own words.

> **What the Narrator keeps about you**
>
> Only your own words: things you started and came back to. The Narrator reads them before a scene, to leave you room for them. Nobody in the story knows them.
>
> "I am the herald of the Hollow King"
> The Silent Mill · and twice more
> Cross out
>
> Crossed out. The Narrator no longer has it.
>
> Nothing here yet. A line appears when you come back to something you started.
>
> It is still here. Try crossing it out again.

> **Что Рассказчик о тебе помнит**
>
> Только твои слова: то, с чего ты начинаешь и к чему возвращаешься. Рассказчик читает их перед сценой, чтобы оставить этому место. В самой истории о них никто не знает.
>
> «Я — вестник Полого Короля»
> «Тихая мельница» · и ещё два раза
> Вычеркнуть
>
> Вычеркнуто. У Рассказчика этого больше нет.
>
> Пока пусто. Строка появится, когда ты вернёшься к своей затее.
>
> Строка на месте. Попробуй вычеркнуть ещё раз.

## 14. Not verified, and reads owed

- Whether tool definitions already travel to the device as a versioned prompt pack (decision 0140): read in the decision, not checked in code.
- Where the cloud host keeps a roster between games: `docs/design/cloud-host-fly-design.md` names run records by account and no roster. The page needs the same place the roster gets, and the front must hand it to the game and take it back.
- An account does not exist in `crates/nat20-table/src/` yet; 2A on a local table rests on item 5.
- Whether the seat contract crate is changed under the same order as Rule 1; I assumed it is.
- Where the app shows anything between adventures: nat20-app was not read.
- That a human turn is always one typed line: the stamp takes all the human's lines of the turn.
- That a scripted human can sit at a table with a live Narrator for E4 and E5: `scripted.rs` has scripted humans; I did not check that pairing.
- No run was read for this page. Whether the Narrator makes the mark is E4's question, not an assumption.
- Zoya's board check, with this draft among her files: to be quoted here verbatim.
- Vera: §13 goes to her alone, without the rest of this page. Would Vera get through this alone? Not known until she reads it; her answer is quoted here verbatim, and PR 6 waits for it.
