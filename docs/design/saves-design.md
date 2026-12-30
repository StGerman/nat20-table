# Saves: a story waits for its player

- **Status:** Accepted by Stas (project thread, 2026-12-29 22:47Z), with four things dropped (§12), to be built now, with the lobby. Decision: [0176](../decisions/0176-a-story-opens-where-it-stopped-or-at-its-scene.md). Rows: §10.
- **Asked for by Stas** (card, 2026-12-29 21:39Z): saves go into v1, knowing that v1 ships later for it. A story the player left has no time limit and survives a server failure. Changed on his answers of 22:25Z: old builds are not kept, and before v1.0 a save that a new build cannot read is deleted, with the version said.
- **Takes from CON-93** its saves half. The serverless table in the same row stays after v1.
- **Goes with** [Your stories](https://github.com/StGerman/nat20-table/pull/1137) (table #1137), which designs the screen and says what the lobby needs from a save. *The lobby* is the small server the phone asks first ("the front" in decision 0141).
- **Changes:** `cloud-host-fly-design.md` §2 and §3 (a lost Machine and 30 idle minutes no longer end a game), spec R3, R6 and R8, the cloud scope's exit rows 3 and 11.

## 1. Summary

The table writes a save after every beat. When the player comes back, tonight or in a year, a table starts from it:

1. **Where it stopped:** the same turn, the same dice to come. This works as long as the rules have not changed under the story.
2. **If they have, at the start of the scene it stopped in.** Everything before that scene stands.
3. **If today's build cannot read the save at all,** the player is told which version the story was played on and which one runs now, and the save is deleted.

There is one build, today's. By the runs in §2, a story left for a day or two opens where it stopped, and one left for a week mostly at its scene's start. Before v1.0 nobody promises old saves (Stas); after it, not decided.

The retelling: "I asked the girl about her father, and my phone died. The next evening I pressed Continue and she answered."

## 2. What was checked

On table main 5472fae3, a release build on a 4-core cloud container. The runs are Stas's and the all-AI ones of 2026-12-12 to 12-28.

| Question | Answer |
| --- | --- |
| What does a table lose today when its process stops? | Everything but the record. The engine, the loop, the agents' sessions and the seat's log are in memory only |
| Can the engine be rebuilt from its log? | Yes, exactly. Stas's whole Mill of 12-28, played on his Mac, was replayed on Linux: same rolls, same log heads |
| How long does that take late in a game? | About 10 s for all 3,452 requests, and **6.4 s** for the 180 that change something. That was the longest of the runs tried; the others took 0.15 to 1 s. Not measured on Fly's shared CPU |
| Can a newer build replay an older game? | **Not for long.** Of 7 runs up to 3 days old, 6 replayed. Of 6 runs 4 to 10 days old, none did: a pregen needed a new choice, a new reaction rule asked a new question |
| Does an engine roster (`save_roster`) hold a story? | No. It has no Hit Points and no scene, and loading it gives a Long Rest |
| What does an agent's new session know? | The scene as it stands, its notes and the summaries of earlier scenes. **Nothing said in this scene.** After a night the Narrator would have forgotten the conversation |
| Will an updated app sit down at an old table? | No. Seat and agent wires are compared by hash, so any change of theirs shuts the other side out |

So a save that is only a log to replay would last about a week of our merges. That is why there is a second, coarser one.

## 3. The two saves

| | **The exact save** | **The scene save** |
| --- | --- | --- |
| Written | after every beat | when a scene opens |
| Holds | the engine's log as the table writes it already, each answer with its `ok`, log head and rolls; the table's state at the last beat; the player's answers | the party and its world as a roster (`save_roster`, contract §4.15), as it is today; the scene's id; the part of the table's state that belongs to the story |
| Opened by | a build that gives the same answers to the same requests | a build with the same format number |
| The player loses | nothing, or the beat in hand after a crash | what happened in this scene; the party comes to it rested |
| Format | none: a field missing or unknown is another build's save, which is no harm, the scene save is next | a number, raised by hand when an old one can no longer be read |

**One state file, not two.** Every field of the table's state says one of three things: *story* (goes into both saves), *scene* (into the exact one) or *not saved*. A new field does not compile until someone says which.

**What is on disk already is not written again.** The seat's log is `seat-wire.jsonl` and the transcript is `transcript.jsonl`; the engine's log is `engine-log.jsonl`. The state only says how long each file was. What a file holds past that is the beat that was lost: opening the story moves it into the record's `struck/<n>/` and cuts the file, so the audit reads whole files and never a roll that was struck (Rule 4).

**The scene save is taken as the scene loads, before anything is told in it,** so nothing of its opening happens twice. The table asks for the roster then. A roster keeps no Hit Points and no spent spells, and loading one is a Long Rest, so a scene that starts again starts with a rested party (Stas dropped the exact numbers, §12). Three things a roster does not say stand beside it in the save, and the engine takes them back with it (`new_session`'s `resume`, protocol §4.15): the flags set so far, the dead, who stay dead, and that this is the same visit, so a site's day and contract count do not move. One thing is not kept: what a foe that fled has already paid in Experience Points (API-117), so met again after such an opening it pays in full.

**A beat** is one step of the table's loop: the player's move, what the companions and foes do about it, and the telling. The Mill of 12-28 had 105.

**Why after a step, and not at any moment.** Between two steps nothing of the game is held in a running function: it is all in the table's state. Inside a step it is not (the votes on a road card, a half-made level-up).

**The player's answer is saved as it arrives,** in `answers.jsonl`. A phone that locks right after "Send" is the ordinary way to leave. The story opens at the last beat, takes the saved answer to the first question it asks, if it is still that question, told in the same words, and goes on.

**Dice.** The rebuilt engine stands at the same place in its dice, so closing the app after a bad roll and coming back gives the same roll for the same move.

## 4. Opening a story

1. Read the exact save. If it is damaged, or another build's, go to step 5.
2. Send the seat's log to the phone at once, so the page is there to read while the rest starts. The seat's `hello` names a new run, `<run>.<opening>`; the app already draws a new run from an empty page.
3. Replay the engine's requests that changed something, comparing each answer's `ok`, log head and rolls with the log. The first difference goes to step 5. Dina's digest keeps its own loop, which goes on past a difference.
4. Put back the table's state, start every agent on a new session, and take the next step.
5. **The scene save:** start the engine with the roster, load the scene, and tell the player in one line (§8). It is a run of its own, with its own record, and the page starts at this scene. When the difference shows in step 3 the page is already on the phone, so the phone is let go and comes back to this one. Each agent has its notes and the summaries of the scenes before, and the Narrator is told that the scene starts again.
6. **Deleted:** the scene save has another format number. The player is told both versions (§8), and the save goes. The game's record stays, as R8 says.
7. Anything else that goes wrong deletes nothing: a file that did not arrive, a crash, no room for a Machine, or an engine that refuses the party though the number is right. That last one is our bug, and it must not wipe every story opened that day. The player is told the story is safe and to try later.

A save names the build that wrote it as `run.json` does, with a number counted as the app counts its own.

**Agents always start on new sessions.** The phone keeps an agent's history for 7 days, but that history may hold a beat the table has struck. A new session is told what it is told today, **and this scene's lines as that agent heard them** (its own viewer, Rule 3). 0140 already asks for this when a new phone comes in the middle of a scene; the code sends only the tool calls.

**The time** has no target. Row 5 measures once on Fly how long the page and the player's turn take after Continue. If that is too long, the engine can skip working out legal moves while it replays; that is where the time goes.

## 5. When we change the game

- A change to rules, scenes or heroes needs nothing. A story that it touches opens at its scene's start by itself.
- A change that makes old scene saves unreadable raises the format number (`SCENE_FORMAT` in `crates/nat20-table/src/save.rs`), and the PR says so. No migration is written.
- A test opens the scene save of the last merge, so nobody breaks saves without noticing. It is not a promise: the PR that breaks them on purpose replaces the fixture (`NAT20_RECORD_SCENE_SAVE=1` on the test `an_earlier_builds_scene_save_opens`).
- The seat and agent wires stay compared by hash. The table and the app are both today's.

**Before v1.0 ships this is decided again.** We will be merging every day then too, and a friend's story would live by the same rules.

## 6. In the cloud

```
every beat     Machine ── the beat's lines and the table's state, one object ──► S3  accounts/<account>/<story>/<opening>/

30 min alone   Machine ── "the last beat is stored" ──► the lobby marks the story saved and destroys the Machine

Continue       lobby ── starts one Machine of today's build with read links to this story's files ──► it opens the story (§4)
```

- **Most of it is there already in the design.** 0141 stores the record piece by piece during play. A save adds the table's state and the scene save.
- **One object a beat,** the new lines and the state together, so a half-written beat is never read. It goes up while the player reads, and only the next beat waits for it. 0141 waits before every wake; a lost beat is struck whole, so that buys nothing.
- **One table writes a story.** The lobby starts a new Machine only when Fly says the old one is gone. Each opening writes its own folder and says which beat of the one before it started from, and the lobby keeps only the id of the newest, so a Machine that comes back from the dead changes nothing. On Continue the lobby finds the last beat in S3; it is not called at every beat.
- **A lost host** costs the beat in hand. The phone asks the lobby for its story, as with Continue.
- **A piece the secret scan refuses** stays with the lobby as today and is missing from the save, so that story opens at the start of its scene, from the newest scene save that was stored.
- **No token is in a save.** `/open` gives new ones each time. So the phone knows a cloud story by its id, which `/open` and `GET /stories` give it, and never by its token.
- **Deleting** a story deletes everything under it; deleting the account deletes every story (0141's order stands). When a story ends, its table state and scene save go and its record stays, as R8 says.
- **Cost.** All the files of the 12-28 Mill are 15 MB, so a thousand such stories are 15 GB in S3, well under a dollar a month.

## 7. On the Mac

- A story's save lies in its run's folder, beside the record it continues. `~/.nat20/stories/<run>.json`, for this user only, says which table it was, its link's tokens and what it plays.
- **A restarted server knows its stories** and opens one when its phone comes. Nothing is replayed before that.
- **The phone's link goes on working:** the story keeps its table id and its tokens (in that file, never in the save), and the server takes its last port again. The phone knows a Mac's story by that token. If something else holds the port, a link that works only at home is dead until its code is scanned again; a link over iroh names the Mac, not the port, and goes on working.
- `nat20 stop` puts a table away, and its story stays: it opens when its phone comes, or at once if the phone is still there. A story that has ended is forgotten, its save too, and its record stays. One is removed by removing its file. A table with no phone stays in memory until the server stops, as today.
- A phone whose story can't be opened is answered 503, never 401: the app reads a 401 as "this story is gone".
- All-AI games are not saved. Nobody left them.

Would Vera lose a story on a Mac? By deleting it, or by an update that breaks saves.

## 8. The words

English first; the Russian says «ты».

| When | English | Russian |
| --- | --- | --- |
| The story is opening | the page as it was, and "Opening your story…" | «Открываем твою историю…» |
| Stopped early, at the plan's limit say | the table's line on why and until when, as today; the story stays on the list | как сегодня; история остаётся в списке |
| Put away after 30 minutes | nothing. It opens where it was | ничего |
| A beat was lost in a crash | "The connection failed and the last moment was lost. Everything before it is kept." Then the story goes on from the player's saved answer, so nobody types it twice | «Связь прервалась, и последний момент потерялся. Всё, что было до него, сохранилось.» |
| Opened at the scene's start | "This scene starts again", over: "We have changed the game since you last played, so you play this scene from its beginning. Everything said, found and fought in it is undone, and everything before it is kept. You and your companions start it rested and unhurt." | «Сцена начинается заново», под ним: «Мы изменили игру, поэтому эту сцену придётся сыграть с самого начала. Разговоры, находки и бои в ней отменяются, а то, что было раньше, сохранилось. Ты и твои спутники начинаете её отдохнувшими и невредимыми.» |
| The save is deleted | "Your story in The Silent Mill can't be opened any more. We have changed the game: this is version 231, and it can't read a story from version 216. This is our doing, not yours. If you like, you can begin The Silent Mill anew." · New story | «Твою историю «Тихая мельница» больше не открыть. Мы изменили игру: сейчас это версия 231, и истории из версии 216 она не читает. Это сделали мы, а не ты. Если захочешь, эту историю можно начать заново.» · Новая история |
| It did not open for another reason | the lobby's: "Your story is safe, but it did not open. Give it a few minutes." | «Твоя история цела, но не открылась. Подожди несколько минут.» |

Would Vera get through this alone? The first way, yes; the second, only just; the third ends her evening. She read the drafts on 2026-12-29 (the `vera` agent, only the words on the screens):

| Vera | So |
| --- | --- |
| The answered question: "the girl answering a day late, as if she had been thinking it over all night" made her smile | the player's answer is saved as it arrives (§3) |
| The lost beat: "it says the connection failed, not me", but "I don't see my own words offered back to me" | the saved answer is used after a crash too |
| The scene again: "Losing progress is what makes me quit. After a year I hardly remember the fight, so I would sigh and go on. **After a week I would have closed it there.**" | known, and taken by Stas for now («Ок», 2026-12-29). It is the main reason to decide again before v1.0 (§5) |
| The deleted story: "the numbers came before the news", and "'stories that old'… about a story from last night". "This is where I close the app for the evening." | the news comes first, and nothing calls the story old |
| "'You are as well' first sounded to me like 'you are too'"; "the 'you' changes person in the middle of the sentence" | the sentence is gone: the party has rested |

She read the two lines twice more with CON-149 (2026-12-30), English and Russian. "Still to come" was a riddle ("I remember those talks"), so the line says that they are undone; "rested" did not say healed; and a story that can't be opened left her with nothing to do next. After that: "What I did in that scene is gone, and what came before it is still there." The deleted story still ends her evening: "I don't sit there wondering what I pressed wrong, but the evenings are still gone." She looked for where to begin anew, so that page needs its button (CON-151).

## 9. What a player would really do

| | Does it work? |
| --- | --- |
| "I sent my move and locked the phone. I am back tomorrow" | Yes: the move is answered |
| "I have been away for a week" | Mostly at the scene's start |
| "I have been away for half a year" | At the scene's start, or not at all if a merge broke saves |
| "The bus went into a tunnel in the middle of a fight" | Yes, as today: a pause |
| "The server fell over" | Yes: one beat is played again |
| "That roll was terrible. I will close the app and try again" | The same move gives the same roll |
| "Let me go back to before I hit the reeve" | No. A story has one save, the present (CON-145) |

## 10. Order, and what tests it

Every row but the last is tested with no model (decision 0080). Rows 1 to 4 need nothing in the cloud and go first.

| # | Task | What | Size | Test |
| --- | --- | --- | --- | --- |
| 1 | CON-146 | The exact save: the table's state as a file, each field *story*, *scene* or *not saved*, and the replay shared with the digest | L | scripted games: at **every** beat the state is written and read back the same; at a few beats of each scene the table is thrown away and opened again. The log, page and rolls end the same as in a game nobody stopped |
| 2 | CON-147 | Agents' new sessions are told this scene's lines | S | each agent is told what its viewer heard and no more |
| 3 | CON-148 | The Mac: stories in a folder, a restarted server, the link | M | kill the server in mid-beat and start it on the same folder; the same link sits down |
| 4 | CON-149 | The scene save, and the deletion | M | open the Mill at every scene: the same scene, party and story, rested; a fallen hero stays fallen. A changed rule opens at the scene, another format number deletes, a missing file and a refused party delete nothing |
| 5 | CON-150 | The cloud: pieces to S3, the lobby's row, one writer. After CON-73, CON-76 and CON-78 | L | against a stand-in for Fly and S3: a lost Machine, two Machines at once, a damaged file, a held piece. Then one story left overnight on Fly and opened the next day, its times written down: a live run smaller than the exit run |
| 6 | CON-151 | The app: the lines of §8, and the page before the table is ready | S | recorded seats |
| 7 | CON-81 | The friend leaves the Mill in the middle and finishes it another day | | a person, inside the cloud exit's row 10 |

Rows 1 to 3 give Stas saves on his Mac before there is a cloud. Rows 1 and 5 are the large ones; Claude's guess is 6 PRs in all.

## 11. Not here

The serverless table (after v1, CON-93); saving all-AI games; old builds kept for old stories. Several saves of one story, going back, and moving a story between a Mac and the cloud are a task of their own, CON-145 (Stas, 2026-12-29).

## 12. Dropped, and still open

`/simplify` read this design at Stas's ask, and he chose from its list (2026-12-29 22:47Z). Four things are out, and wait in the backlog as CON-152:

| Dropped | So |
| --- | --- |
| Hit Points and spent spells in the scene save | a scene that starts again starts with a rested party |
| On the Mac: putting a table away after 30 minutes, `nat20 delete`, saved stories in `nat20 ls` | nothing changes in play |
| Time targets for opening | measured once, on Fly |
| The lobby handing on a piece the secret scan held | that story opens at its scene's start |

Kept from the same list: the page before the table is ready, the scene save, the exact save, and saves on the Mac.

**Open:** may a merge still delete a friend's story after v1.0? Asked before v1.0 ships (spec §10).
