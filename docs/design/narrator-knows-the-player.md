# The Narrator knows the player: system design

Status: Proposed. Lev Neiman, 2026-12-18, branch `table/narrator-knows-the-player-design` at 0677db09. No scope document: the goals are Stas's ask of 2026-12-18 (Astr's criterion below, and Story-space 15 as it stands in `bible/commandments.md` on this branch). Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read are not run yet (§13).

**One sentence first.** Read alone, the criterion works against the player: a Narrator graded only on "knows what story this person wants" learns to serve the same story five times, so this design tests it together with the last half of the rule (something never tried, someone else for an evening).

The criterion (Astr, passed on by Stas): after five adventures with the same Narrator the player feels they have long played together, because the Narrator knows which story this person will want to play, not because it remembers a hero's name.

## 1. Summary

The Narrator keeps one page about the human, and every word on it is the human's own: the lines they typed when they started something, came back to it, or tried it again after it failed. The page belongs to the person, outlives the adventure, and is read by the Narrator when each scene opens. The player never sees the page; they see a scene that has room for what they keep reaching for, answered as that world would answer it, with the scene's own question still beside it.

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
| Page | Code, at the run's end, from the marks. No model. Up to five leads, each a list of the human's lines with their stamps. | With the person, outside any roster or world (choice 2). Deleted with their account. | The Narrator, in the seed of every scene session: at most three leads. | A person, a thing or a risk in the scene that gives one lead room, as that world would have it. |

The three verbs of the rule are counted from the stamps, never judged: **started** is a lead's first mark, **returned** is a mark in a later scene or adventure, **after failure** is a mark that follows one whose check failed.

What the Narrator's seed gains (Narrator only; the claim is the one in decision 0144, the wording of the line is invented):

> What {human} has reached for before, in their own words. Nobody in this world has heard any of it.
> - L1 "I am the herald of the Hollow King" (The Silent Mill, the green). Came back to it twice, once after a failed check.

No sentence about the person is stored anywhere. The Narrator reads the lines fresh each time and decides what to offer; that reading is never written down, so it cannot harden into a type.

## 4. Rules

Each is one sentence; the layer that tests it is in brackets.

1. Every word on the page was typed by the human or stamped by code. [no model]
2. A mark is accepted only in a turn that answers a line of the human's, and its check result is the engine's, never an argument. [no model]
3. A lead is carried to the page only if the human came back to it at least once. [no model]
4. The page holds at most five leads, and a lead not marked for two adventures running leaves it. [no model]
5. The seed shows at most three leads: those marked in the most adventures, ties to the latest. [no model]
6. The page reaches the Narrator's seed and nothing else: no player view, no companion's input, no seat event, and no tool argument but `remember`'s own `lead`, so it can change no DC, check or outcome (Rules 3 and 4). [no model]
7. With no human seat, no page is read or written. [no model]
8. No person of the world knows anything from the page. [judge on a small live scene]
9. A lead adds room beside the scene's own question and never replaces or delays it (Story-space 8). [judge on a small live scene]
10. Room for a lead is offered once an adventure; if the human walks past it, it is not offered again that adventure. [person reading a full run]

Rules 3 to 5 are how "a player can change their mind" is kept: two evenings as someone else and the old lead is gone, with nobody having ruled on what kind of player they are.

## 5. Carrier per owed row

No board was given with this ask. One neighbour is owed by decision 0144: a record of claims that outlives the adventure (`docs/design/witnesses-and-promises.md`). It is a different record and stays apart: that one says what people of the world heard and belongs to the world; the page says what a person reaches for and belongs to the person. Rule 8 is the wall between them.

Considered first, and why it fails: carrying the Narrator's `remember` notes and summaries into the next adventure (the old plan in AGT-22). They are the Narrator's prose about one world; in another pack they are stale fiction, and about the human they are a model's sentence about a person.

## 6. Contract

Goals: nothing new crosses the engine boundary; the model contributes one id and nothing else; the page can be rebuilt from transcripts.

- **Engine wire: no change.** `remember` is a table tool and never reaches the engine; the check result is read from the existing `CheckResolved` event.
- **Narrator's tool:** `remember` gains an optional `lead`. Additive. The prompt pack that carries tool definitions gets a new version (decision 0140).
- **Transcript:** a `memory:dm` record gains an optional `lead` object (id, the human's line, pack, scene, check: none, passed or failed, roll id). Additive; Narrator-only channel.
- **Page file, format 1,** and two counts in `run.json` (leads read, leads written, or why not).
- **Seat wire: no change** under choice 3A.

## 7. Failure

- The Narrator never marks: the page stays empty and the game plays as it does today.
- A mark is refused (no human line in the turn): the fact is still remembered, the lead is dropped, the Narrator is told in one line and plays on.
- The page cannot be read at the start: the run plays with an empty page, sets the file aside and says so in `run.json`. The player is told nothing.
- A run dies: it writes no page; its marks stay in its transcript, and a rebuild can read them.
- The model does not answer: there is no new wake, so nothing new can time out.

## 8. Out

- **The draw.** The page is not shown at "Pick a road card" in this cut. It goes in when a full run shows that room given by a changed line alone goes unnoticed.
- **A count of ways never tried** (fights, bargains, searches). "Keep offering things they have never tried" rests on Story-space 8 and rule 9 for now. It comes back if a trace shows the Narrator narrowing.
- **Companions.** Their players' interests are authored on their cards (the archetypes page). They never read the page.
- **Which adventure to offer next** on the home screen: a product question, after this is played.
- **Telling the player that the Narrator keeps their lines** (onboarding words): Vera's and Stas's, with the cloud sign-up.

## 9. PRs

1. **The mark.** `remember` takes `lead`; the table stamps and refuses; the `pacing` part asks for the mark when the human starts something or returns to it. Tests for rules 2 and 7. Depends on nothing.
2. **The small live scene** for the mark (exit row E4), on the green with a scripted human. Depends on 1. It runs before anything else is built: see Risks.
3. **The page.** Built at the run's end, kept with the person, rules 1 and 3 to 5, rebuilt from transcripts. Depends on 1; on choice 2.
4. **The read.** The seed block, the `pacing` lines for rules 8 to 10, the sentinel test for rule 6. Depends on 3.
5. **Two judge checks** proposed to the narration judge: a person of the world knows something from the page (rule 8); a scene's own question is missing or late where a lead got room (rule 9). Depends on 4.
6. Only under 3B: the player's view of their page, with its words read by Vera.

## 10. Risks

The part most likely to sink it: the Narrator does not make the mark, or marks every line. A mark is one more thing to remember inside a timed turn. Cheapest test: PR 2, five replays of one scene, before the page exists.

The second: the rut. A mechanism that feeds a player what they did before is a corridor with good manners. Rules 4, 9 and 10 are the guard, and the second question of the five-evening test (§12) is its check.

## 11. Decisions for Stas

Answer with codes, for example "1A 2A 3A 4B".

1. **Who writes the mark.** 1A: the Narrator marks it in play, in the turn it happens, and the table stamps the line and the result. 1B: one wake at the adventure's end asks the Narrator what the human kept coming back to. Recommend 1A: 1B costs nothing in play, but it writes from the Narrator's summaries with no line to check it against, and what it writes is a sentence about a person.
2. **Whose the page is.** 2A: the person's (their account; on a local table, the home folder), whatever hero or party they play. 2B: the party's, saved in the roster. Recommend 2A: under 2B a new hero meets a Narrator who has never seen its player.
3. **Who may see it.** 3A: the Narrator alone; the player sees only what it does to the game. 3B: the player may also open their own page between adventures and strike a line. Recommend 3A: it costs the player one thing, that a misread is corrected only by playing differently for two adventures; 3B costs a seat view, new words for Vera, and a page the player starts to manage.
4. **What gates this design's exit.** 4A: the five-evening test with a person. 4B: the two-adventure run (E6); the five-evening test is played once in Friends and Family and reported. Recommend 4B: three packs exist today, so five evenings means replays.

Not a choice, unless you disagree: accepting this refines decision 0034 (agent memory lasts one run). The Narrator's notes still last one run; the human's own lines now outlive it. A Proposed record follows your answers, and AGT-22's part about the human becomes this design.

Rules I am following where the rulebook is silent:

5. On a local table one home folder is one person.
6. Every Narrator voice reads the same page; "the same Narrator" in the criterion means the table, not a voice.
7. The human's typed lines may be kept between adventures at all, under their account and deleted with it (decision 0141).

## 12. Exit rows

| Row | What must hold | Lowest layer |
| --- | --- | --- |
| E1 | Replaying a recorded transcript with marks builds the page; twice builds the same page; rules 3, 4 and 5 hold on it. | no model |
| E2 | A sentinel line on the page reaches the Narrator's seed and no player's input, companion's input or seat event; deleting the account leaves no page. | no model |
| E3 | A mark with no human line in the turn is refused; a mark's check result equals the engine's for that roll id. | no model |
| E4 | On the green, a scripted human makes a claim, fails its check and repeats it in the next scene: in at least 4 of 5 replays the transcript holds marks for that one lead in both scenes, and for no other. | small live scene |
| E5 | One scene opening played three times, with page A, page B and an empty page: a blind reader given the two pages matches the openings, and in all three the scene's own question is offered. | small live scene, a blind reader |
| E6 | Two adventures by one human on one page: in the second, the human marks a lead carried from the first; the trace names the narration line that gave it room; no judge flag under rule 8 that Stas confirms. | full run |
| E7 | The five-evening test below. | person |

**The five-evening test.** One person plays five adventures on one page, with no script. After the fifth, before any log, two questions, answered in their own words:

1. What did the Narrator do tonight that it would not have done for a stranger?
2. What did you do tonight that you had never done at this table?

Then the trace. The first answer must walk back: a lead carried in a seed, the narration line that gave it room, the player's own mark after it. The second must name something that is on no lead. Fail: no answer to either, or the first answer traces to nothing on the page (then the feeling came from elsewhere and the page did not earn it). When two people have done it, a blind reader matches each first answer to its run, as in the paired retelling of `witnesses-and-promises.md`; answers that fit either run fail.

Cost, said plainly: five evenings of one person for one result.

## 13. Not verified, and reads owed

- Whether tool definitions already travel to the device as a versioned prompt pack (decision 0140): read in the decision, not checked in code.
- Where the cloud host keeps a roster between games: `docs/design/cloud-host-fly-design.md` names run records by account and no roster. The page needs the same place the roster gets.
- An account does not exist in `crates/nat20-table/src/` yet; choice 2A on a local table rests on item 5.
- That a human turn is always one typed line: the stamp takes all the human's lines of the turn.
- That a scripted human can sit at a table with a live Narrator for E4: `scripted.rs` has scripted humans; I did not check that pairing.
- No run was read for this page. Whether the Narrator makes the mark is E4's question, not an assumption.
- Zoya's board check, with this draft among her files: to be quoted here verbatim.
- Vera: no line a player sees is written in this draft. Would Vera get through this alone? Under 3A her screen does not change; under 3B the page's words go to her first.
