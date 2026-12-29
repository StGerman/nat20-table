# Your stories, on one screen: design

- **Status:** Proposed. Decision: [0175](../decisions/0175-the-phone-keeps-its-stories.md). No rows until Stas accepts it.
- **Asked for by Stas** (project thread, 2026-12-29): can the app show the open tables, "where each table is, who it is played as and which chapter it is at", with two sides to it: the look of the lobby, and how it fits Fly and the v1 scope. He picked the look the same evening, on a card: A, the latest story is the page.
- **Two words.** *The lobby* is a server: the small one of ours the phone asks first, `nat20-lobby` on Fly, called "the front" in 0141 and 0142 (renamed by Stas, 2026-12-29). It keeps the accounts, starts a Machine for each game and hands the phone its link. No game runs on it. *Your stories* is the screen this page designs.
- **Drawn:** the app canvas, page [Lobby](https://claude.ai/artifact/QdTgMytUhzNxjBbZvYmtXw#page-lobby).
- **Changes, once accepted:** the choice recorded in CON-105 on 2026-12-17 ("No player-facing screen"; CON-105 stays Stas's own admin list); `cloud-deploy-design.md` §2.2 (`/open`); `cloud-host-fly-design.md` §2 and §3 (what the lobby stores, the reconciler); the spec's R6, if §6 is accepted; nat20-app `docs/picture-book-spec.md` §5.3 and §5.10.

## 1. Summary

The app opens on the story you played last: its name, who you are in it, where you stand, and **Continue**. Your other stories are lines under it. **New story** asks who you play and which story.

The retelling: "I put the phone down in the mill yard. Next evening it opened on the mill, said I was Torva and still in the yard, and I pressed Continue."

## 2. What there is today

Read on table main 5f228e0a and app master e01deb5.

| Fact | Where |
| --- | --- |
| The app keeps one link, the last table's, and shows the Mac's name, not the story's | `AppFlow.lastTable`, `LinkScreen` |
| A seated phone is told everything a story's line needs: the adventure's title, the human's hero, the place's name and drawing | the seat's `hello`, `SeatPlace` |
| A game with a phone at its seat does not go on without that phone: the phone runs the agents | decision 0140, CON-36 |
| `nat20 ls` and `GET /admin/tables` have no place, on purpose, and answer only on the Mac itself | `nat20-seat-contract/src/admin.rs` |
| The cloud, as designed: one open table per account, asking again gives it back; 30 minutes with no phone end it; no saves in v1 | spec R3 and R6, CON-93 |
| No row draws the screen where a friend chooses a hero and a story. `OpenTable` is `{ adventure, language }`, with no hero | `cloud-deploy-design.md` §2.2, CON-80 |
| A made hero is a folder on the table server's disk. A game Machine's disk is thrown away with it, so in the cloud a made hero would be lost after one story | `made_hero::save`, `cloud-host-fly-design.md` §2 |

The last two rows are gaps in the cloud design with or without this screen: v1.0 needs both the own hero and the cloud.

## 3. Rules

| Rule | |
| --- | --- |
| L1 | A story says its title, who you play, the name of the last place **this seat was told of**, and when you last played. Never a scene's number or a count of scenes: "3 of 6" gives away the length. Nothing a player view does not already hold (Rule 3). |
| L2 | The latest story is the page. The others stand under it, newest first. |
| L3 | Opening the app never sits you down. Only Continue, or a tap on a line, does (app spec A3 stays). |
| L4 | Looking at your stories never wakes, starts or holds a table. |
| L5 | A story on a Mac says so, because a sleeping Mac is something the player can fix. A cloud story says nothing about where it runs. |
| L6 | A story whose Mac does not answer stays, with "Try again". Only a table that answers that it does not know the story, or an ended story, takes it off the list, and then with one plain line. |
| L7 | A new story never ends an open one unasked. With a cloud story open, New story first says which story ends, by name. |
| L8 | A table's link stays in the Keychain. No line, log or picture of the screen holds it. |
| L9 | A hero you made belongs to your account, not to a table. |

## 4. How the phone knows

**The phone keeps the list itself.** While you sit at a table, the app writes a small card from what the seat has already told it: title, hero, the place's name and drawing, whether it is a Mac's, and the time. Since the game waits for the phone, the card is still true when you come back.

- No new route on the Mac, no change to the seat wire and no polling. The Mac half is an app change only and can ship before the cloud.
- It lists the tables this phone has sat at. It is not a list of everything on the Mac: that is the menu app's.
- Whether the Mac answers is learned when Continue is pressed.
- What the phone cannot know is a cloud story opened on another device, or before a reinstall. The lobby answers that (§5).

Rejected: asking each table for its card over the seat token. It is a new route, a dial for every story each time the app opens, and it tells the phone what it already knows.

## 5. New story, and what the lobby answers

Contract first (Rule 1), all on the lobby, all with the account token. These are changes to messages that no code has yet (CON-73 is `todo`).

| Route | Answers |
| --- | --- |
| `GET /open` | the account's open story, or none: title, hero, asleep or not, kept until when. Read from the lobby's own database, so it wakes nothing (L4) |
| `POST /open` with `continue` | the open table's link, after waking it when it sleeps (§6); `no_story` when there is none |
| `POST /open` with `new { adventure, hero?, language, instead_of? }` | a new table. With a story open and `instead_of` missing or naming another one, the answer is the open story and nothing is ended (L7, R3) |
| `POST /open` with `arrivals { language }` | a visit to the arrivals book, to make a hero. It is not a story and does not take the story's place; one visit at a time |
| `GET /adventures` | the stories a player may open, each with its title and one line about it |
| `GET /heroes`, `GET /heroes/{id}/face` | the account's made heroes, in the shapes `/admin/heroes` has today |

**The New story screen.** Who you play: the heroes you made, the story's own hero, and "New hero", which opens the arrivals book. Which story: the list. Then "Begin". The camera stays behind a small button, "From a Mac". Until the lobby is built, that button is all there is, as the scan is today.

- A story gets its line from the studio, one sentence, written and read there like any other text a player sees (Zoya, then Vera). The three lines on the canvas are placeholders.
- Which stories are offered is a flag in the pack, so a draft on main is not offered to a friend.

**Heroes kept by account (L9).** The lobby keeps each made hero in its database: the build, the card, the face when there is one, and the party as its last run saved it, with the file beside it that says how that run ended (decision 0169). A Machine gets the chosen hero's files from the lobby when it starts, and hands them back when the book closes or a run ends, on the way the journal's chunks already take to the lobby. Deleting the account deletes them with its row.

- In v1 a hero made on a Mac stays on that Mac, and an account's hero stays in the cloud.
- The arrivals clerk still thinks over the relay wire, which iroh does not carry, so in the cloud nobody can make a hero until CON-129 is done. That makes CON-129 a v1.0 need, not P2.

## 6. How long a left story lives (open: Stas's card)

| | A friend who left for the evening | Cost and risk |
| --- | --- | --- |
| **Sleep for a day** (recommended) | finds the story where it was | needs the check below; not a save, a lost host still loses the story |
| 30 minutes, as in the spec | has lost it, and the screen is nearly always empty | nothing to build |
| Real saves in v1 (CON-93) | finds it whenever they come | the largest row of the three; v1.0 moves |

**Sleeping.** After 30 minutes with no phone the table hands its last journal chunk over and tells the lobby it is idle. The lobby **suspends** the Machine: Fly keeps its memory and charges for storage only (Machines of 2 GB or less; ours is 512 MB). A day later the lobby ends the story, writes the journal's closing marker itself and destroys the Machine without waking it.

**Waking.** iroh cannot wake a table. The Machine dials our relay outward, so asleep it has no connection there, and iroh-relay 1.7.0 drops packets for a peer that is not connected (`server/clients.rs`, `send_packet`). Fly's proxy wakes a Machine only for a request that comes through that proxy, and iroh does not. So the lobby does it, inside the Continue the player presses anyway:

```
Continue ── HTTPS ──► lobby: POST /open { continue }
                        └─ asleep? Machines API: start ──► the Machine resumes, dials the relay again
         ◄── the link ──┘  once the table says it is back
phone ── iroh, by our relay ──► the table
```

- The reconciler leaves a sleeping Machine alone until its day is over: today's rule, "no heartbeat for 40 minutes", would stop it.
- `--max-tables` counts tables awake. Waking into a full service answers `host_busy`, and the story stays asleep.
- Fly does not guarantee a snapshot. A Machine that comes up with no game in it says so, and the player reads "This story was lost, and not by you."

**To check before anything is built on it** (one short spike, our own server on Fly, no model): suspend a live table for a minute, an hour and a night, then resume. Pass: the engine answers the same state, iroh is back at the relay and a phone line dials it within 5 seconds, no timer of ours fires for the time slept, and the journal goes on. If it fails, the fallback is to keep the Machine running for the day, about $0.12 for a left story at Fly's published price for this size.

## 7. The words

English first; the Russian says «ты».

| Where | Line |
| --- | --- |
| The page | "You are Torva, and you are in the mill yard." · Continue · "Played yesterday evening · On your Mac" |
| A cloud story, asleep | "Kept for you until tomorrow evening" |
| The Mac does not answer | "This story is on your Mac, and it does not answer. Wake the Mac, and the story goes on." · Try again |
| The Mac no longer has it | "Your Mac no longer has this story." · Take it off the list |
| The day is over | "This story waited a day and was put away." · New story |
| New story with one open | "You are still in The Silent Mill. Beginning a new story ends it." · Go back to the mill · End it and begin |

Would Vera get through this alone? The first four, yes. She read the first draft of the screens on 2026-12-29: "'Kept for you until tomorrow, 9:40 pm'. Kept by whom? And at 9:41, what, thrown out?… I don't like losing my place." and, of the Mac that does not answer, "This one I understood at once." The words were changed after that. She reads this table again, whole, before the app PR.

What the look stands on (Nina's search, links opened): no rule picks between the three drawn. Apple's [Launching](https://developer.apple.com/design/human-interface-guidelines/launching) (rule), "Restore the previous state when your app restarts so people can continue where they left off", is closest to A. Apple's [Lists and tables](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables) (rule), "Prefer displaying text in a list or table", spoke for B, the plain list, and A keeps a list under the page.

## 8. Order, and what tests it

| # | Where | What | Size | Lowest layer that tests it (decision 0080) |
| --- | --- | --- | --- | --- |
| 1 | app | Your stories over the tables this phone sat at: the cards, the page, the lines, "Try again", taking a story off. Needs no cloud | M | a test with no model: cards from recorded seat tapes, order, no link in any card; screens beside the canvas |
| 2 | Fly | The sleep check of §6 | S | a live run with no model |
| 3 | table | CON-73 widened: `/open`'s three asks, `GET /open`, `/adventures`, `/heroes` | L, as today | a test with no model: L7 with two devices asking; `GET /open` starts nothing |
| 4 | table | Heroes and their party kept by account | M | a test with no model: a hero made on one Machine sits at a table on another; deletion leaves none |
| 5 | table | Sleep, wake, the end of the day (if Stas picks it and 2 passes) | M | a test with no model against a fake Machines API, then one night on Fly |
| 6 | app | CON-80 widened: the New story screen, the cloud story in Your stories | M | the same as 1, with a recorded lobby server |
| 7 | app, table | CON-129, raised to a v1.0 need | M | its own row |

Row 1 is worth having by itself: it replaces "Last table: MacBook Air" with the story's name, the hero and the place.

## 9. Not here

Several cloud stories at once (after CON-93); starting a new story on a Mac from the phone; one hero on both a Mac and the cloud; a shelf of finished stories; notifications; other people's tables.

## 10. Open with Stas

1. How long does a left cloud story live in v1: a day asleep, 30 minutes, or real saves? Recommended: a day asleep, after the check.
2. Is this design accepted, so its rows can be written? Row 1 can start at once.
