# Saves: a story waits without a limit

- **Status:** Proposed. Decision: [0176](../decisions/0176-a-story-opens-on-its-own-build-or-at-its-scene.md). No rows and no code until Stas accepts it.
- **Asked for by Stas** (card, 2026-12-29 21:39Z): saves go into v1, knowing that v1 ships later for it. A story the player left lives without a limit and survives a server failure.
- **Takes from CON-93** its saves half. The serverless table in the same row stays after v1.
- **Goes with** [Your stories](https://github.com/StGerman/nat20-table/pull/1137) (table #1137), which designs the screen and says what the lobby needs from a save. *The lobby* is the small server the phone asks first ("the front" in decision 0141).
- **Changes, once accepted:** `cloud-host-fly-design.md` §2 and §3 (a lost Machine and 30 idle minutes no longer end a game), spec R3, R6 and R8, the cloud scope's exit rows 3 and 11. The spec, the scope and the roadmap are edited in this PR.

## 1. Summary

The table writes a save after every beat. When the player comes back, tonight or in a year, a table starts from it:

1. **On the build the story was played on**, the story opens exactly where it stopped: the same turn, the same dice to come.
2. **When that build cannot open it**, the story opens on today's build **at the start of the scene it stopped in**. Everything before that scene stands.

The second way is the promise "without a limit". The first is what the player gets nearly always.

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
| Does Fly keep an old image? | [Only while some Machine uses it](https://docs.fly.io/blueprints/using-base-images-for-faster-deployments), a stopped one included |

So a save that is only a log to replay would last about a week of our merges. That is why there are two ways to open a story.

## 3. The two saves

| | **The exact save** | **The scene save** |
| --- | --- | --- |
| Written | after every beat | when a scene opens |
| Holds | the engine's requests from the seed on; the table's own state at the last beat, the time played included; the seat's log; the player's answer, if one was given since | the party as it entered the scene (level, gear, purse, Hit Points, spent spells and uses, conditions); what the world remembers; the scene's id; the agents' notes and summaries; the page so far, as plain told lines |
| Opened by | a build that gives the same answers to the same requests, as the story's own does | every build from v1.0 on |
| The player loses | nothing, or the beat in hand after a crash | what happened in this scene |
| Format | private to the build; one number, no promise | a contract: it only grows, under Rules 1 and 2 |

**A beat** is one step of the table's loop: the player's move, what the companions and foes do about it, and the telling. The Mill of 12-28 had 105.

**Why after a step, and not at any moment.** Between two steps nothing of the game is held in a running function: it is all in the table's state. Inside a step it is not (the votes on a road card, a half-made level-up).

**The player's answer is saved as it arrives.** A phone that locks right after "Send" is the ordinary way to leave. The story opens at the last beat, takes the saved answer to the first question it asks, if it is still that question, and goes on.

**Dice.** The rebuilt engine stands at the same place in its dice, so closing the app after a bad roll and coming back gives the same roll for the same move. A beat that was lost is struck out whole: its rolls and lines are kept aside in the record, marked as struck, and the audit reads the story as it stands (Rule 4).

## 4. Opening a story

1. Read the exact save. If it is damaged, or its format number is not this build's, go to step 5.
2. Send the seat's log to the phone at once, so the page is there to read while the rest starts. The seat's `hello` names a new run, `<run>.<opening>`; the app already draws a new run from an empty page.
3. Replay the engine's requests, comparing each answer's `ok`, log head and rolls with the record. The first difference goes to step 5.
4. Put back the table's state, start every agent on a new session, and take the next step.
5. **The scene save:** start the engine with the party as it was, load the scene, and tell the player in one line (§8). The page is drawn anew, up to the scene's first paragraph.
6. If that fails too, nothing is written, the save stays as it was and the lobby tells the player their story is safe.

**Agents always start on new sessions.** The phone keeps an agent's history for 7 days, but that history may hold a beat the table has struck. A new session is told what it is told today, **and this scene's lines as that agent heard them** (its own viewer, Rule 3). That is new, and it also mends today's new phone in the middle of a scene.

**The time.** From Continue: the page in 10 s, the player's turn in 20 s, for 19 openings of 20. These are targets to be measured on Fly by the first row that starts a Machine. If the replay misses them, the engine skips working out legal moves while it replays; that is where the time goes.

## 5. Which build opens a story

| Where | Rule |
| --- | --- |
| Cloud | The story remembers its image. The lobby starts that image as long as the player's app speaks its wires and Stas has not retired it. Otherwise it starts today's image, which opens the scene save |
| Mac | There is one build: the one installed. It tries the exact save, and after an update that changed the rules it falls back to the scene save. Whoever updates the Mac finishes the scene first, or replays it |

The lobby answers "which build" from its own row for the story (image, wire versions), with no Machine started.

Three things make this hold:

- **Images are kept.** For each image that a saved story names, one stopped Machine keeps it in Fly's registry, at [$0.15 per GB a month](https://docs.fly.io/about/billing). The reconciler removes it with the last such story.
- **Wires grow, they do not break.** From v1.0 the seat and agent wires follow Rule 2, and the two sides compare the version, not the hash. That needs more than the check gone, because today a table refuses any message with a field it does not know (`deny_unknown_fields`), and an old image can't be taught later. So before v1.0 both sides pass over fields and messages they do not know, and each `hello` says the wire's minor version, so the newer side sends the older one only what it knows. The hash check stays until this is built and tested. A change that an old table could not play with is a major version, and its stories open from the scene save. Saves are not the only reason: today every change of a wire shuts out each friend whose app has not updated yet.
- **Old scene saves are tested for ever.** Each release adds one scene save to the fixtures, and every build must open all of them. A pack offered to players keeps its scene ids; a scene that is taken out names the one that stands for it.

`nat20 retire <image>` is for a build with a security hole or a bug that stops stories. Its stories go on at their scene's start.

## 6. In the cloud

```
every beat     Machine ── new lines, then the table's state ──► S3  accounts/<account>/<story>/<opening>/
                       └─ "beat n is stored" ──► the lobby's row for the story

30 min alone   Machine ── last beat stored ──► the lobby marks the story saved and destroys the Machine

Continue       lobby ── starts one Machine with read links to this story's files ──► it opens the story (§4)
```

- **Most of it is there already in the design.** 0141 stores the record beat by beat and starts nothing new until the last piece is stored. A save adds the table's state, the scene save and the seat's log to the same pieces.
- **The state goes last** and says how many lines of each file it stands on. A half-written piece is never read.
- **One table writes a story.** The lobby starts a new Machine only when Fly says the old one is gone. Each opening writes its own folder, and the lobby takes "stored" only from the Machine it started last, so a Machine that comes back from the dead changes nothing.
- **A lost host** costs the beat in hand. The phone asks the lobby for its story, as with Continue.
- **A piece the secret scan refuses** stays with the lobby as today, and the lobby hands it to the next Machine, so the save has no hole.
- **No token is in a save.** `/open` gives new ones each time. So the phone knows a cloud story by its id, which `/open` and `GET /stories` give it, and never by its token.
- **Deleting** a story deletes everything under it; deleting the account deletes every story (0141's order stands). When a story ends, its table state and scene save go and its record stays, as R8 says.
- **Cost.** All the files of the 12-28 Mill are 15 MB, so a thousand such stories are 15 GB in S3, well under a dollar a month. An image is not measured; at 0.5 GB, a kept one costs 7.5 cents a month.

## 7. On the Mac

- Saves are in `~/.nat20/stories/<story>/`, for this user only.
- **A restarted server knows its stories.** It lists them, and opens one when its phone comes. Nothing is replayed before that.
- **The phone's link goes on working:** the story keeps its table id and its tokens (in a file beside the save, never in it), and the server takes its last port again. The phone knows a Mac's story by that token. If something else holds the port, a link that works only at home is dead until its code is scanned again; a link over iroh names the Mac, not the port, and goes on working.
- A table with no phone for 30 minutes is put away, as in the cloud.
- `nat20 stop` puts a table away; `nat20 delete` is what removes a story. `nat20 ls` shows the saved ones.
- All-AI games are not saved. Nobody left them.

Would Vera lose a story on a Mac? Only by deleting it.

## 8. The words

English first; the Russian says «ты».

| When | Line |
| --- | --- |
| The story is opening | the page as it was, and "Opening your story…" |
| Put away after 30 minutes | nothing. It opens where it was |
| A beat was lost in a crash | "The connection failed and the last moment was lost. Everything before it is kept." Then the story goes on from the player's saved answer, so nobody types it twice |
| Opened at the scene's start | "The Silent Mill has changed since you last played, and this scene starts again. Your talks and fights in it are still to come, and you are as you were when you arrived. Everything before this scene is kept." |
| It did not open | the lobby's: "Your story is safe, but it did not open. Give it a few minutes." |

Would Vera get through this alone? The first way, yes; the second, only just. She read two drafts on 2026-12-29 (the `vera` agent, only the words on the screens):

| Vera | So |
| --- | --- |
| The answered question: "the girl answering a day late, as if she had been thinking it over all night" made her smile | the player's answer is saved as it arrives (§3) |
| The lost beat: "it says the connection failed, not me", but "I don't see my own words offered back to me" | the saved answer is used after a crash too |
| The scene again: "Losing progress is what makes me quit. After a year I hardly remember the fight, so I would sigh and go on. **After a week I would have closed it there.**" | the scene's start is the last resort, never the ordinary way. The cloud keeps a story's build as long as the story (§5) |
| "'You are as well' first sounded to me like 'you are too'"; "the 'you' changes person in the middle of the sentence" | reworded as above |

The two reworded lines go to her once more before the app PR.

## 9. What a player would really do

| | Does it work? |
| --- | --- |
| "I sent my move and locked the phone. I am back tomorrow" | Yes: the move is answered |
| "I have been away for half a year" | Yes: at the same turn while the build stands, otherwise at the scene's start |
| "The bus went into a tunnel in the middle of a fight" | Yes, as today: a pause |
| "The server fell over" | Yes: one beat is played again |
| "That roll was terrible. I will close the app and try again" | The same move gives the same roll |
| "Let me go back to before I hit the reeve" | No. A story has one save, the present |

## 10. Order, and what tests it

Every row but the last two is tested with no model (decision 0080).

| # | Where | What | Size | Test |
| --- | --- | --- | --- | --- |
| 1 | table | The table's state as a file. Every field is named as saved or not, so a new one does not compile until someone says which | L | scripted games: at **every** beat save, throw the table away, open, go on. The log, page and rolls end the same as in a game nobody stopped |
| 2 | table | Agents' new sessions are told this scene's lines | S | each agent is told what its viewer heard and no more |
| 3 | table | The Mac: stories in a folder, a restarted server, the link | M | kill the server in mid-beat and start it on the same folder; the same link sits down |
| 4 | table | The scene save: the engine's contract first (the party without a Long Rest), then the table | L | open the Mill at every scene; every view is the same as in the running game. A fixture for each release |
| 5 | table, app | Wires that read what they do not know, then compared by version. Must be in the first v1.0 image | M | the recorded tapes with unknown fields and messages put in, read by both sides; an app one minor version ahead and one behind play a scripted scene |
| 6 | table | The cloud: pieces to S3, the lobby's row, one writer, kept images. Joins CON-76, CON-78 and CON-100 | L | against a stand-in for Fly and S3: a lost Machine, two Machines at once, a damaged file, a retired image |
| 7 | app | The two lines, and the page before the table is ready | S | recorded seats |
| 8 | | A story left overnight on Fly, opened the next day, with the times of §4 | | a live run smaller than the exit run |
| 9 | | The friend leaves the Mill in the middle and finishes it another day | | a person, inside the cloud exit's row 10 |

Rows 1 to 3 give Stas saves on his Mac before there is a cloud. Rows 1, 4 and 6 are the large ones; Claude's guess is 8 to 10 PRs in all.

## 11. Not here

The serverless table (after v1, CON-93); several saves of one story, or going back; a scene save that also holds what was done in the scene (who fell, what was taken), which is the next step if stories in the cloud do open at a scene's start; moving a story between a Mac and the cloud; saving all-AI games.

## 12. Open with Stas

1. Is the design accepted, so its rows can be written?
2. Is it right that a story whose build is gone goes on from the start of its scene, and not from the very turn? Claude's recommendation: yes. The exact turn on every later build would mean that no merge may ever change what an old game did, and the check in §2 shows that a week of our merges does.
