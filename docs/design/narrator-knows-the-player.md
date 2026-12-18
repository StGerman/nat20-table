# The Narrator knows the player: system design

Status: Proposed. Lev Neiman, 2026-12-18, branch `table/narrator-knows-the-player-design`; third draft, after Stas's answers of 2026-12-18 17:47Z (§11), Vera's read of §13 and Zoya's board check (§14). No scope document: the goals are Stas's ask of 2026-12-18 (Astr's criterion below, and Story-space 15 as it stands in `bible/commandments.md` on this branch). Decision: 0146 (Proposed), which refines 0034. Author's read: this page carries no verdict on itself.

**One sentence first.** Read alone, the criterion works against the player: a Narrator graded only on "knows what story this person wants" learns to serve the same story five times, so this design tests it together with the last half of the rule (something never tried, someone else for an evening).

The criterion (Astr, passed on by Stas): after five adventures with the same Narrator the player feels they have long played together, because the Narrator knows which story this person will want to play, not because it remembers a hero's name.

## 1. Summary

The Narrator keeps one page of the human's own words: the lines they typed when they started something, came back to it, or tried it again after a failed check. The page belongs to the person, outlives the adventure, and is read by the Narrator when each scene opens. In play the player sees a scene with room for what they keep reaching for, answered as that world would answer it, with the scene's own question still beside it; between adventures they can open the page and cross an entry out.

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
| Page | Code, at the run's end, from the marks. No model. Up to three leads; of each, the human's first line and their latest two, with the stamps. | With the person, outside any roster or world. Deleted with their account. | The Narrator, in the seed of every scene session: the whole page. The person, between adventures: the same lines. | In play, room for one lead in the scene, as that world would have it (how: choice Z2). At an adventure's end, one line when the page gained an entry. Between adventures, their own words (§13). |
| Strike | The person, between adventures, on their own page. | On the page: the struck lead's id, without its words. | The page builder, so that no rebuild brings the lead back. | The entry is gone. |

The three verbs of the rule are counted from the stamps, never judged: **started** is a lead's first mark, **returned** is a mark in a later scene or adventure, **after failure** is a mark that follows one whose check failed. A failure here is a failed check and nothing else: a lost vote, a refusal or a boast nobody believed counts as a return, because only the engine rules a failure (Guardrail 1).

What the Narrator's seed gains (Narrator only; the claim is the one in decision 0144, the wording of the line is invented):

> What {human} has reached for before, in their own words. This page tells nobody in the world anything: a person here knows a line only if a deed or your own notes say they heard it.
> - L1 "I am the herald of the Hollow King" (The Silent Mill, the green). Came back to it twice, once after a failed check.

No sentence about the person is stored anywhere. The Narrator reads the lines fresh each time and decides what to offer; that reading is never written down, so it cannot harden into a type. That is also what makes the page safe to show: it holds nothing the player did not type.

## 4. Rules

Each is one sentence; the layer that tests it is in brackets.

1. Every word on the page was typed by the human or stamped by code. [no model]
2. A mark is accepted only in a turn that answers a line of the human's, and its check result is the engine's, never an argument. [no model]
3. A lead is carried to the page only if the human came back to it at least once. [no model]
4. The page holds at most three leads, those marked most recently. [no model]
5. A lead not marked for two adventures running leaves the page. [no model]
6. The whole page reaches the Narrator's seed and its owner's view and nothing else: no other player's view, no companion's input, no event at the table, and no tool argument but `remember`'s own `lead`, so it can change no DC, check or outcome (Rules 3 and 4). [no model]
7. The owner's view shows each lead as the player's own lines, each with the adventure it was said in, and has no count, check result, roll id or scene id. [no model]
8. A struck lead leaves the page and the next seed at once, and no rebuild brings it back. [no model]
9. When a run's end adds a lead to the page, the player is told so in one line at that adventure's end. [no model]
10. With no human seat, no page is read or written. [no model]
11. The page tells no person of the world anything: what someone there knows comes only from the world's own records. [judge on a small live scene]
12. A lead adds room beside the scene's own question and never replaces or delays it (Story-space 8). [judge on a small live scene]
13. Room for a lead is offered once an adventure; if the human walks past it, it is not offered again that adventure. [person reading a full run]

Rules 3 to 5 are how "a player can change their mind" is kept by play: two evenings as someone else and the old lead is gone. Rule 8 is the same thing done by hand. A struck lead may form again if the player comes back to it in play; nothing is barred, because a bar would be a stored verdict on the person (§11, item 9).

Changed in this draft: the page held five leads and the seed showed three; now both are three. The player is told the Narrator reads the page, so the Narrator reads all of it.

## 5. Carrier per owed row

The page pays no board row and opens none (Zoya's check, §14). The herald's claim, the Hollow King's name and the promise to the captive stay owed to deeds; where the page holds the same line, it is the person's copy and not a carrier.

One neighbour is owed by decision 0144: a record of claims that outlives the adventure (`docs/design/witnesses-and-promises.md`). It stays apart: that one says what people of the world heard and belongs to the world; the page says what a person reaches for and belongs to the person. Rule 11 is the wall between them, and it cuts one way only: the page gives nobody knowledge, and it takes none away from a witness who heard the line said.

Considered first, and why it fails: carrying the Narrator's `remember` notes and summaries into the next adventure (the old plan in AGT-22). They are the Narrator's prose about one world; in another pack they are stale fiction, and about the human they are a model's sentence about a person.

## 6. Contract

Goals: nothing new crosses the engine boundary; the model contributes one id and nothing else; the page can be rebuilt from transcripts; the owner's view type cannot carry a hidden value.

- **Engine wire: no change.** `remember` is a table tool and never reaches the engine; the check result is read from the existing `CheckResolved` event.
- **Narrator's tool:** `remember` gains an optional `lead`. Additive. The prompt pack that carries tool definitions gets a new version (decision 0140).
- **Transcript:** a `memory:dm` record gains an optional `lead` object (id, the human's line, pack, scene, check: none, passed or failed, roll id). Additive; Narrator-only channel.
- **Page file, format 1** (leads, and the ids of struck leads), and two counts in `run.json` (leads read, leads written, or why not).
- **The owner's view: two new operations beside the account,** read my page and strike a lead. Not the seat wire: a seat exists only at a table in play, and the page is opened between adventures. On a local table they sit with the `/admin` routes (types in `crates/nat20-seat-contract/src/admin.rs` first, then the server); on the cloud host, with the front's account routes. A new view type, owner only, shaped by rule 7. Additive.
- **The line of rule 9** is one new event to the human's seat at the adventure's end, saying only that the page gained an entry. Additive.
- **The screen** is the Fine Print app's (StGerman/nat20-app); the browser page here is frozen (decision 0113) and does not get it.

## 7. Failure

- The Narrator never marks: the page stays empty and the game plays as it does today.
- A mark is refused (no human line in the turn): the fact is still remembered, the lead is dropped, the Narrator is told in one line and plays on.
- The page cannot be read at the start: the run plays with an empty page, sets the file aside and says so in `run.json`. The player is told nothing in play; their page shows as empty.
- A strike fails: the page is unchanged and the player is told the entry is still there (§13).
- A run dies: it writes no page; its marks stay in its transcript, and a rebuild can read them.
- The model does not answer: there is no new wake, so nothing new can time out.

## 8. Out

- **The draw.** The page is not shown at "Pick a road card" in this cut. Whether it ever is waits on Zoya's amendment AM-2 (what a person reaches for never weights the pick of a card), which is hers to bring to Stas.
- **A count of ways never tried** (fights, bargains, searches). "Keep offering things they have never tried" rests on Story-space 8 and rule 12 for now. It comes back if a trace shows the Narrator narrowing.
- **Companions.** Their players' interests are authored on their cards (the archetypes page). They never read the page.
- **Which adventure to offer next** on the home screen: a product question, after this is played.
- **Editing or adding a line.** The player can cross out, never write: a line they wrote for the Narrator is a request, and this page records what was done.
- **The page in play.** It is not shown during a game: a list open beside the scene becomes a meter to play to.

## 9. PRs

1. **The mark.** `remember` takes `lead`; the table stamps and refuses; the `pacing` part asks for the mark when the human starts something or returns to it. Tests for rules 2 and 10. Depends on nothing.
2. **The small live scene** for the mark (exit row E4), on the green with a scripted human. Depends on 1. It runs before anything else is built: see Risks.
3. **The page.** Built at the run's end, kept with the person, rules 1 and 3 to 5, rebuilt from transcripts. Depends on 1.
4. **The read.** The seed block, the `pacing` lines for rules 11 to 13 as choice Z2 leaves them, the sentinel test for rule 6. Depends on 3; on Z2.
5. **Two judge checks** proposed to the narration judge: the page gave a person of the world knowledge (rule 11); a scene's own question is missing or late where a lead got room (rule 12). Depends on 4.
6. **The owner's view.** The two operations, the view type, the strike, the line at an adventure's end, rules 7 to 9, with the words of §13 as Vera leaves them. Depends on 3. The screen in the app follows it there.

## 10. Risks

The part most likely to sink it: the Narrator does not make the mark, or marks every line. A mark is one more thing to remember inside a timed turn. Cheapest test: PR 2, five replays of one scene, before the page exists.

The second: the rut. A mechanism that feeds a player what they did before is a corridor with good manners. Rules 5, 12 and 13 are the guard, and the second question of the five-evening test (§12) is its check.

The third: built, and nobody feels it. Under Z2's B the room comes only from who is already in the pack, and in a pack with nobody to answer a lead the player sees nothing. E5 is the cheapest test of that.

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

Still open. One choice, under Zoya's name for it:

**Z2. How a lead gets room.**
- Z2A: the Narrator may bring in a person, a thing or a risk the pack does not have.
- Z2B: room comes only from people and things the pack already has, in their own written words.
- I recommend Z2B, as Zoya does: a changed line from someone already there is the smallest carrier, and a person brought in for one player's taste is story nobody wrote. It costs the player this: in a pack where nobody has anything to say to their lead, they see nothing that adventure. E5 tests whether Z2B is enough to be noticed; if a blind reader cannot match the openings, the choice comes back with that evidence.

Decided when the Friends and Family test is planned (nothing before it needs them):

- **Which five adventures.** Five different packs, or any five games with replays. My recommendation: five different packs; in a replay the same scenes bring the same leads back and the test proves little. It costs a wait for two more packs, because three exist.
- **How many real players close it.** One, by the two questions and the trace, or two, with a blind match between them. My recommendation: one; two doubles the wait for evidence of the same kind, and the match is still run and reported when a second player exists.

## 12. Exit rows

| Row | What must hold | Lowest layer | Who |
| --- | --- | --- | --- |
| E1 | Replaying a recorded transcript with marks builds the page; twice builds the same page; rules 3, 4 and 5 hold on it. | no model | a test |
| E2 | A sentinel line on the page reaches the Narrator's seed and its owner's view, and no other player's input, companion's input or event at the table; the owner's view carries no count, check result, roll id or scene id; deleting the account leaves no page. | no model | a test |
| E3 | A mark with no human line in the turn is refused; a mark's check result equals the engine's for that roll id. | no model | a test |
| E4 | On the green, a scripted human makes a claim, fails its check and repeats it in the next scene: in at least 4 of 5 replays the transcript holds marks for that one lead in both scenes, and for no other. | small live scene | a scripted human |
| E5 | One scene opening played three times, with page A, page B and an empty page: a blind reader given the two pages matches the openings, and in all three the scene's own question is offered. | small live scene, a blind reader | a scripted human |
| E6 | Two adventures by one player on one page: in the second, the player marks a lead carried from the first; the trace names the narration line that gave it room; no judge flag under rule 11 that Stas confirms. | full run | a real player, not Stas |
| E7 | The five-evening test below. | person | a real player, not Stas |
| E8 | A struck lead is absent from the page, the next seed and a rebuild; with a game in play the page is refused; a run that adds a lead sends the one line of rule 9, and a run that adds none sends nothing. | no model | a test |

**Built and closed are two states.** The design is *built* when E1 to E5 and E8 pass; that can be reported as soon as it is true. It is *closed* only when E6 and E7 are passed by real players who are not on the project (Friends and Family). A run of Stas's, a scripted human, an AI in the seat or Vera's read can rehearse E6 and E7 and is reported as a rehearsal; none of them closes anything. Stas still records the verdict on a real player's run.

One thing this works against: the numbers in rules 3 to 5 and in E4 are guesses, and the only play that may confirm them comes last, so a rehearsal may change a number but never pass a row.

**The five-evening test.** One real player plays five adventures on one page, with no script. After the fifth, before any log, two questions, answered in their own words:

1. What did the Narrator do tonight that it would not have done for a stranger?
2. What did you do tonight that you had never done at this table?

Then the trace. The first answer must walk back: a lead carried in a seed, the narration line that gave it room, the player's own mark after it. The second must name something that is on no lead. Fail: no answer to either, or the first answer traces to nothing on the page (then the feeling came from elsewhere and the page did not earn it). A player who opened their page before answering is noted in the record: they may be quoting the list.

Cost, said plainly: five evenings of one stranger for one result.

## 13. The player's page: words (second draft for Vera)

Everything below is what a player would see, and nothing else. The two quoted lines stand for the player's own words, said at two different moments of one adventure.

> The Narrator has remembered some of your words from this adventure.
> Look
>
> **Your words the Narrator remembers**
>
> Only your own words are here: what you started, and what you said about it later. The Narrator, who runs your game, rereads them at the start of every scene, in case the scene has room for what you started. The page tells nobody in the story anything; those who heard you there remember it without the page. You can cross an entry out, and the Narrator will stop rereading it.
>
> "I am the herald of the Hollow King"
> The Silent Mill
> "I say it again: I am the herald of the Hollow King"
> The Silent Mill
> Cross out
>
> Crossed out. This entry is gone from the page.
>
> Nothing here yet. The Narrator has remembered none of your words so far.
>
> The entry is still here. Try crossing it out again.

> Рассказчик запомнил кое-что из твоих слов в этом приключении.
> Посмотреть
>
> **Твои слова, которые помнит Рассказчик**
>
> Здесь только твои слова: что начато тобой и что сказано об этом позже. Рассказчик, который ведёт твою игру, перечитывает их в начале каждой сцены, на случай, если в сцене найдётся место для начатого тобой. Сама страница никому в истории ничего не рассказывает; кто слышал тебя там, помнит и без неё. Запись можно вычеркнуть, и Рассказчик перестанет её перечитывать.
>
> «Я — вестник Полого короля»
> «Тихая мельница»
> «Повторяю: я вестник Полого короля»
> «Тихая мельница»
> Вычеркнуть
>
> Вычеркнуто. Этой записи на странице больше нет.
>
> Пока пусто. Рассказчик ещё не запомнил ничего из твоих слов.
>
> Запись на месте. Попробуй вычеркнуть ещё раз.

## 14. Reads, and what is not verified

**Vera,** on the second draft's §13 (quoted in the PR; her full answer is in a PR comment). Where she became a passenger: «Нигде. Решение на экране одно, вычеркнуть или нет, и выбираю его я.» Where she stopped believing: «По моей памяти, я сказала это один раз, в шутку. Если экран утверждает, что трижды, я перестаю доверять либо ему, либо себе.» What it changed: the count is gone and each entry shows the player's own lines (rule 7); the player is told when the page gains an entry (rule 9), because she felt written down without being told; the two languages were rewritten to say the same thing. The block above has not been read by her yet.

**Zoya,** board check with the second draft among her files (quoted in the PR; the full check is in a PR comment). Her verdict: "Ready to go back to Stas as codes Z1 to Z3, alongside 9 to 11. §13 is not ready for Vera until Z1 is answered." What it changed: Z1 and Z3 corrected as facts (§3, §13), item 9 recorded as the bible's answer, Z2 left open in §11, §5 says the page pays no board row, the heading no longer says "about you", the page and the seed are both three leads. Her amendments AM-1 and AM-2 are hers; §8's draw waits on AM-2.

Not verified:

- Whether tool definitions already travel to the device as a versioned prompt pack (decision 0140): read in the decision, not checked in code.
- Where the cloud host keeps a roster between games: `docs/design/cloud-host-fly-design.md` names run records by account and no roster. The page needs the same place the roster gets, and the front must hand it to the game and take it back.
- An account does not exist in `crates/nat20-table/src/` yet; 2A on a local table rests on item 5.
- Whether the seat contract crate is changed under the same order as Rule 1; I assumed it is.
- Where the app shows anything between adventures or at an adventure's end: nat20-app was not read.
- That a human turn is always one typed line: the stamp takes all the human's lines of the turn.
- That a scripted human can sit at a table with a live Narrator for E4 and E5: `scripted.rs` has scripted humans; I did not check that pairing.
- No run was read for this page. Whether the Narrator makes the mark is E4's question, not an assumption.
