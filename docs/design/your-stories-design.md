# Your stories, on one screen: design

- **Status:** Accepted by Stas (card in the project thread, 2026-12-29 21:44Z). Decision: [0175](../decisions/0175-the-phone-keeps-its-stories.md). Rows: §8.
- **Asked for by Stas** (project thread, 2026-12-29): can the app show the open tables, "where each table is, who it is played as and which chapter it is at", with two sides to it: the look of the lobby, and how it fits Fly and the v1 scope. He picked the look the same evening, on a card: A, the latest story is the page. On a second card he put saves into v1, so a left story waits without a limit.
- **Two words.** *The lobby* is a server: the small one of ours the phone asks first, `nat20-lobby` on Fly, called "the front" in 0141 and 0142 (renamed by Stas, 2026-12-29). It keeps the accounts, starts a Machine for each game and hands the phone its link. No game runs on it. *Your stories* is the screen this page designs.
- **Drawn:** the app canvas, page [Lobby](https://claude.ai/artifact/QdTgMytUhzNxjBbZvYmtXw#page-lobby).
- **Changes:** the choice recorded in CON-105 on 2026-12-17 ("No player-facing screen"; CON-105 stays Stas's own admin list); `cloud-deploy-design.md` §2.2 (`/open`); `cloud-host-fly-design.md` §2 and §3 (what the lobby stores, the reconciler); the spec's R3 and R6 (§6); nat20-app `docs/picture-book-spec.md` §5.3 and §5.10.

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
| The cloud, as designed: one open table per account, asking again gives it back; 30 minutes with no phone end it; no saves in v1. Saves in v1 are Stas's change of 2026-12-29 | spec R3 and R6, CON-93 |
| A game Machine already sends its record off the Machine after every wake | `cloud-host-fly-design.md` §2 |
| No row draws the screen where a friend chooses a hero and a story. `OpenTable` is `{ adventure, language }`, with no hero | `cloud-deploy-design.md` §2.2, CON-80 |
| A made hero is a folder on the table server's disk. A game Machine's disk is thrown away with it, so in the cloud a made hero would be lost after one story | `made_hero::save`, `cloud-host-fly-design.md` §2 |

The missing choice of hero and story and the lost made hero are gaps in the cloud design with or without this screen: v1.0 needs both the own hero and the cloud.

## 3. Rules

| Rule | |
| --- | --- |
| L1 | A story says its title, who you play, the name of the last place **this seat was told of**, and when you last played. Never a scene's number or a count of scenes: "3 of 6" gives away the length. Nothing a player view does not already hold (Rule 3). |
| L2 | The latest story is the page. The others stand under it, newest first. |
| L3 | Opening the app never sits you down. Only Continue, or a tap on a line, does (app spec A3 stays). |
| L4 | Looking at your stories never wakes, starts or holds a table. |
| L5 | A story on a Mac says so, because a sleeping Mac is something the player can fix. A cloud story says nothing about where it runs. |
| L6 | A story whose Mac does not answer stays, with "Try again". Only a table that answers that it does not know the story, an ended story, or a save that was deleted (L11), takes it off the list, and then with one plain line. An ended one goes when the player leaves its table, so an app closed before the ending was read still finds it. |
| L7 | A new story never ends another. The one you leave is saved and stays on your list. |
| L8 | A table's link stays in the Keychain. No line, log or picture of the screen holds it. |
| L9 | A hero you made belongs to your account, not to a table. |
| L10 | A made hero is in one story at a time. Until it ends, New story shows them as "in a story" and does not offer them: the party a hero keeps (0169) has one last run, not two. A story's own hero can be in several. |
| L11 | A left story has no time limit. It leaves the list when it ends, when the player takes it off, or when the account is deleted. Before v1.0 there is one more way: when today's build cannot read its save, the save is deleted and the player is told both versions (`saves-design.md` §4; Stas, 2026-12-29). |
| L12 | A hero's face on a line or on the New story screen is painted. The pencil heads are too poor at that size (Stas, 2026-12-29). |

## 4. How the phone knows

**The phone keeps the list itself.** While you sit at a table, the app writes a small card from what the seat has already told it: title, hero, the place's name and drawing, whether it is a Mac's, and the time. Since the game waits for the phone, the card is still true when you come back.

- No new route on the Mac, no change to the seat wire and no polling. The Mac half is an app change only and can ship before the cloud.
- It lists the tables this phone has sat at. It is not a list of everything on the Mac: that is the menu app's.
- Whether the Mac answers is learned when Continue is pressed.
- What the phone cannot know is a cloud story played on another device, or before a reinstall. The lobby answers that (§5).

Rejected: asking each table for its card over the seat token. It is a new route, a dial for every story each time the app opens, and it tells the phone what it already knows.

## 5. New story, and what the lobby answers

Contract first (Rule 1), all on the lobby, all with the account token. These are changes to messages that no code has yet (CON-73 is `todo`).

| Route | Answers |
| --- | --- |
| `GET /stories` | the account's stories that have not ended: id, title, hero, the place's name, last played. Read from the lobby's own database, so it wakes nothing (L4) |
| `POST /open` with `continue { story }` | the link of that story's table, started from its save when no Machine is running it (§6); `no_story` when there is none |
| `POST /open` with `new { adventure, hero?, language }` | a new story and its table's link. Asked twice with the same request id, it gives the same story |
| `POST /open` with `arrivals { language }` | a visit to the arrivals book, to make a hero. It is not a story and is not on the list; one visit at a time |
| `DELETE /stories/{id}` | takes a story off the list for good, its save with it |
| `GET /adventures` | the stories a player may open, each with its title and one line about it |
| `GET /heroes` | the account's made heroes, each with the story they are in |
| `GET /art/{path}` | a face or a pencil figure the other answers name, for a screen that has no table yet |

The phone knows a cloud story by the id that `/open` and `GET /stories` return: every opening gives a new token and a new run. A story on a Mac is known by its table's token, which `saves-design.md` keeps across a restart.

**Many stories, one table running.** R3's "one open table per account" becomes one *running* table per account. Opening another story saves the running one and stops its Machine first, so an account still costs one Machine at most.

**The New story screen.** Who you play: the heroes you made, the story's own hero, and "New hero", which opens the arrivals book. Which story: the list. Then "Begin". The camera stays behind a small button, "Scan a code". Until the lobby is built, that button is all there is, as the scan is today.

- A story gets its line from the studio, one sentence, written and read there like any other text a player sees (Zoya, then Vera). The three lines on the canvas are placeholders.
- Which stories are offered is a flag in the pack, so a draft on main is not offered to a friend.

**Heroes kept by account (L9).** The lobby keeps each made hero in its database, as the folder a table server has for them: the build, the card, and the party as their last story left it, with the file beside it that says how that story ended (decision 0169). A Machine gets the hero's folder before its table opens (`POST /games/{table}/store`) and hands it back: from the arrivals book with `POST /games/{table}/hero`, as soon as the hero is made; from a story with the word that it is over (`POST /games/{table}/left`). In between, the story's own pieces carry the folder, so a story that is deleted leaves its hero as they were before it. Deleting the account deletes its heroes with its row.

- A hero is busy until their story has ended; `GET /heroes` says in which one, and a second story is refused (`hero_busy`). A hero who died is on the list no more.
- In v1 a hero made on a Mac stays on that Mac, and an account's hero stays in the cloud.
- The arrivals clerk is an agent of his table and thinks on the phone as the Narrator does (CON-129), so the book is visited over iroh like any table.

**Faces (L12).** The pregens have painted portraits. For made heroes, one painted fighter is picked for each people, he and she, 26 in all; none is in the game yet, and the other trades are not painted. A made hero whose trade has no painting shows a painted face of the same people and the same he or she until its own is painted.

## 6. A left story is saved

Stas, on a card, 2026-12-29: saves in v1, knowing that v1 ships later for it. Not chosen: a Machine put to sleep on Fly, whose snapshots Fly does not guarantee, and the spec's end after 30 minutes. The saves half of CON-93 moves before v1.0; the serverless table in the same row does not.

How a save is made and read back is its own design, [Saves](saves-design.md) (Accepted, 2026-12-29). This page fixes only what the lobby needs from it:

| Need | Why |
| --- | --- |
| The save is kept up as the game goes, not made on leaving | a lost host costs the player the beat in hand at most |
| It lives off the Machine, by account and story | the Machine is thrown away; `DELETE /account` and `DELETE /stories/{id}` can find it |
| A fresh Machine starts from it, and its seat says the same title, hero and place | the page promised them |

The game Machine already sends its record off after every wake (`cloud-host-fly-design.md` §2), so most of what a save needs may already be stored; the saves design says what is missing.

Two needs this page first had are gone (Stas, 2026-12-29). The lobby does not ask which build can read a story: there is one build, today's, and a story whose rules have changed opens at the start of its scene. Continue has no time target; the time is measured once on Fly (CON-150).

```
no phone for 30 minutes ──► the table hands over its last piece ──► the lobby marks the story saved, destroys the Machine

Continue ── HTTPS ──► lobby: POST /open { continue }
                        └─ no Machine? create one from the story's save ──► it dials our relay
         ◄── the link ──┘  once the table says it is ready
phone ── iroh, by our relay ──► the table
```

- iroh cannot start a table: iroh-relay 1.7.0 drops packets for a peer that is not connected (`server/clients.rs`, `send_packet`). The lobby starts it, inside the Continue the player presses anyway.
- `--max-tables` counts running tables. When the service is full, `/open` answers `host_busy`, and the story stays saved.
- A story that cannot be opened stays on the list, and the player is told so in one line.
- On a Mac the story lives as long as its table server runs, until CON-148 keeps it on the disk with its table's id, token and port. The phone's list does not change then.

## 7. The words

English first; the Russian says «ты».

| Where | Line |
| --- | --- |
| The page | "You are Torva, and you left off at the mill yard." · Continue · "Played yesterday evening · On your Mac" |
| A cloud story | the same, with "Played yesterday evening" and no word on where it is kept |
| Continue, while the table starts | "Opening your story…" |
| The story did not open | "Your story is safe, but it did not open. Give it a few minutes." · Try again |
| The Mac does not answer | "This story is on your Mac, which does not answer. Wake it, and the story goes on." · Try again |
| The same, for a table open on the home network only | "This story is on your Mac, which does not answer. Wake it, and check that the phone is on the same Wi-Fi." · Try again |
| The Mac no longer has it | "This story is no longer on your Mac, so it can't be continued." · Take it off the list |
| Its save was deleted (L11) | "The Silent Mill can't go on. We have changed the game since you played: it is version 231 now, and it can't open a story from version 216. Nothing you did caused it." · New story (`saves-design.md` §8 has the Russian) |
| Deleting a cloud story | "Delete The Silent Mill? You will not be able to go back to it." · Keep it · Delete |
| Taking a Mac's story off | "Take The Silent Mill off this phone? It stays on your Mac. To come back, scan its code there again." · Keep it · Take it off |

Would Vera get through this alone? The ordinary screens, yes. She read all the lines on 2026-12-29 (the `vera` agent, only the words on the screens). "The one on top is the one I was in yesterday: I am Torva, standing in a mill yard, and I press Continue." What stopped her, and what changed:

| Vera | Now |
| --- | --- |
| "'This story is on your Mac, and it does not answer.' On first reading, 'it' is the story." | the Mac does not answer |
| "'Your Mac no longer has this story.': Why not? Who removed it? Did I?" and "That is losing my place, and nobody says why." | the line says why. She would still lose a story there; on a Mac only saves mend that |
| "Is it off the list, or is it destroyed?… And if it is on my Mac, does it stay on the Mac?" | two different questions, one for each case |
| "If I take Korney into a new story, what happens to him on the ship?" | L10: he is busy until his story ends |
| "'From a Mac'… I would not press it, in case it wants something installed." | "Scan a code" |
| "The Yellow Flag has no such note, so where is that one? On the phone? On the internet?" | kept as it is (L5): the note is there only when there is something the player can do |

She read the changed lines twice more before the app PR (app #183), which has her words. The place stands as the table names it, "at the mill yard" and in Russian after a colon, because the wire's names do not inflect.

What the look stands on (Nina's search, links opened): no rule picks between the three drawn. Apple's [Launching](https://developer.apple.com/design/human-interface-guidelines/launching) (rule), "Restore the previous state when your app restarts so people can continue where they left off", is closest to A. Apple's [Lists and tables](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables) (rule), "Prefer displaying text in a list or table", spoke for B, the plain list, and A keeps a list under the page.

## 8. Order, and what tests it

| # | Where | What | Size | Lowest layer that tests it (decision 0080) |
| --- | --- | --- | --- | --- |
| 1 | app | Your stories over the tables this phone sat at: the cards, the page, the lines, "Try again", taking a story off. Needs no cloud | M | a test with no model: cards from recorded seat tapes, order, no link in any card; screens beside the canvas |
| 2 | table | Saves, by their own design | CON-146 to CON-149, and CON-151 in the app | its own design |
| 3 | table | CON-73 widened: `/open`'s three asks, `/stories`, `/adventures`, `/heroes` | L, as today | a test with no model: two devices asking for two stories leave one table running and both on the list; `GET /stories` starts nothing |
| 4 | table | Heroes and their party kept by account | M | a test with no model: a hero made on one Machine sits at a table on another; deletion leaves none |
| 5 | table | Save on idle, start from a save | M | a test with no model against a fake Machines API, then one story left overnight on Fly |
| 6 | app | CON-80 widened: the New story screen, the cloud stories in Your stories | M | the same as 1, with a recorded lobby server |
| 7 | app, table | CON-129, raised to a v1.0 need | M | its own row |
| 8 | studio, app | Painted faces for made heroes: the 26 fighters into the game, then the other trades | M | a test with no model: every people, trade and pronoun gets a painted face |

The rows are CON-143 (1), CON-73 (3), CON-144 (4), CON-80 (6), CON-129 (7) and CHR-35 (8). Saving and starting from a save are CON-146 to CON-149 with the app's lines in CON-151 (2), and CON-150 (5).

Row 1 is worth having by itself: it replaces "Last table: MacBook Air" with the story's name, the hero and the place.

## 9. Not here

How a save is made (its own design); starting a new story on a Mac from the phone; one hero on both a Mac and the cloud; a shelf of finished stories; notifications; other people's tables.
