# Many games on one Machine: a host of games for each build

- **Status:** Accepted (Stas, 2027-01-02, decision card: accept, build now), with decision [0191](../decisions/0191-many-games-share-a-machine.md). It replaces `cloud-host-fly-design.md` §1 (the game's Machine), §3 (caps and tidying) and §6 (cost), and supersedes the host part of decision [0141](../decisions/0141-fly-machine-per-game.md). Records in S3, the lobby, the relay, sign-in and saves stand.
- **Asked for by Stas** (project thread, 2027-01-02): «Давай переделывать жирно каждой сессии по машине а представь что мы заскелимся на тысячи пользователей что ты будешь с этим делать?» In English: a Machine for every session is too fat; what do we do at thousands of users?
- **Inputs:** measurements of 2027-01-02 on table main cbfda7d4 (a 4-core cloud container, release build, scripted Narrator and players, no model; §6); Fly's pages on [pricing](https://docs.fly.io/about/pricing), [CPU](https://docs.fly.io/machines/cpu-performance), [stopping](https://docs.fly.io/blueprints/long-running-tasks) and the [Machines API](https://docs.fly.io/machines/api/working-with-machines-api); the open table #1260 (decision 0187, every merge deployed). Nothing here is measured on Fly, and every number that is an estimate says so.
- **Words:** a **host** is one Fly Machine that holds many games. A **game** is one `nat20 game` process on it, exactly the program that has a Machine to itself today.

## 1. Summary

1. A Fly Machine becomes a **host**: it runs a small program, `nat20 host`, which starts one `nat20 game` process for each game the lobby sends it, up to 16 on 2 shared vCPUs and 2 GB. `nat20 game` does not change.
2. **A host runs one build, the image it was made from, for its whole life.** A deploy makes no host and touches none. New games go to a host of the build the lobby picks for the app (0187); a host whose last game has left goes by itself.
3. This works because saves exist now (0141 named them as its signal to revisit): a lost host costs each of its players the beat in hand, and the story opens from S3 on any other host.
4. **What it buys:** at thousands of players, up to 16 times fewer Machines for Fly's limit and its Create rate, and a smaller bill: for 3,000 players about $75 to $180 a month against $330 (estimate, §11). **At friends' scale it buys nothing a friend would notice**: with merges many times a day, each game mostly sits alone on a host of its own build, as today (§5).
5. Five rows of work, none large but the lobby's (§14). Today's design is no dead end either: the whole change is behind the lobby's `Games` trait, so it can also wait (question 1).

## 2. The shape

```
iPhone ──HTTPS──► lobby (nat20-lobby, scales to zero, SQLite)                    unchanged
   │               │ /open: pick the build (0187), claim a seat on a host of that build
   │               │    no host has room ──► Fly Machines API: create ONE host (app nat20-tables)
   │               ▼ POST /games {order, pass}   (Fly's private network, the host's own pass)
   │     host = one Fly Machine, one build: `nat20 host`   (2 shared vCPUs, 2 GB, at most 16 games)
   │        ├─ nat20 game  table a, user 10001, /data/a ──┐  store, ready, hero, left ──► lobby (HTTPS, as today)
   │        ├─ nat20 game  table b, user 10002, /data/b ──┤  one piece a beat ─────────► S3 (as today)
   │        └─ …                                          │
   └──iroh──► nat20-relay ◄────── iroh, one endpoint and key a game, as today ──────────┘
```

What does not change: the phone's path (lobby, then iroh by the key in the link), the game's four calls to the lobby (protocol §10.2), the pieces in S3, one running table an account, deletion's order, the app `nat20-tables` that no `fly deploy` touches.

## 3. The four answers

| 0141 chose a Machine per game because | With shared hosts |
|---|---|
| **1. A deploy never touches a game in play** | Still true, by the same means. A deploy builds an image and moves the lobby. A host keeps the image it was made from until it is gone, so there is nothing to hand over: no generations, no ports, no drain command. "Draining" is only that the lobby sends an older build's hosts fewer games. A fix to `nat20 host` itself reaches new hosts at once and all of them within 26 hours, because a host takes new games for 12 hours and a game lives 14 at most |
| **2. A crash ends one game** | A game that crashes, hangs or grows is one process, and ends alone. What is new: a host that dies takes up to 16 games. Each player loses at most the beat in hand and opens the story again with Continue; nothing before that beat is lost (§8) |
| **3. We pay for play only** | Still true. A host exists while it has a game, and 5 minutes after. At friends' scale a game alone on a 2 GB host costs 1.8 cents an hour against 0.5 today: under a dollar a month either way. From a few games at once it is cheaper, at thousands about 4 times (§11) |
| **4. The lobby stays simple** | Everything a player touches stays. The `Games` implementation changes from "create a Machine for this game" to "find a seat, create a host only when there is none", and the book learns which host a table is on (§10) |

## 4. Options

Where a game runs, on the measurements of §6:

| | What it is | RAM a game (measured, scripted Mill) | A game that crashes, hangs or grows | Strangers | Change to tested code |
|---|---|---|---|---|---|
| Leave it (0141) | a Machine per game, 512 MB | 512 MB paid, 78 MB used | itself | a microVM each | none |
| A. Many games in one process | `machine::run` as tasks of one `nat20 host` | **18 to 20 MB** | a panic is caught; an abort, a stack overflow or the kernel's memory killer ends **every game on the host**, and a game that spins cannot be stopped alone | one address space | the made heroes' folder is an environment variable and the 14-hour guard calls `process::exit`: both must change in the table and the engine's paths |
| **B. A host program starts a process per game** | `nat20 host` starts `nat20 game`, as Fly does today | **45 MB** private, and 32 MB shared once | itself | a process and a Unix user each, one kernel | **none in `nat20 game`**; the host program is new |

Which build a host runs:

| | What it is | For | Against |
|---|---|---|---|
| **1. One build a host, the image** | as today: the lobby names the image when it creates the host | nothing new to build, publish or trust | at most one partly filled host for each build that has games; at friends' scale that is every host |
| 2. Any build, from a folder the host fetches | each build also published as an archive; the host unpacks it and starts the game from there | one host for all builds, so friends share it; the Machines that only keep an image (0187) go | the binary reads its files at the paths it was built at (`/app`), so two builds need a private mount each; a host that downloads and runs code; a new publish step and its cleaning |

In a line each: **leaving it** holds to a few hundred games at once and then costs about $1,100 a month for each 300 (Machines of 256 MB would take 40% off, unmeasured), and meets Fly's Create rate near 3,000. **Another platform** (Cloudflare Containers, Fargate, 0141's list) changes nothing in this comparison; a host is an ordinary long-lived process, so this design asks less of Fly than today's: create, list and destroy a Machine.

**Claude's proposal: B with 1.** B costs about twice A's memory, which is about $1,250 a month at 3,000 games held around the clock (estimate), and buys that one game's fault stays its own, that a story whose save crashes its game cannot take 15 strangers down each time its player presses Continue, and that `nat20 game` is untouched. B also keeps 2 open, since each game is a process with its own binary; A closes it. Later steps and their numbers are in §12.

## 5. What it buys, and what it does not

- **At friends' scale, nothing visible.** Main deploys several times an hour on a working day, and 0187 gives each new game the newest build its app can talk to. Two friends who start 20 minutes apart are mostly on two builds, so on two hosts. Cost, start time and Machine count are then today's, with one more program in the path.
- **Sharing starts when games of one build overlap**, which is a matter of players, not of design: at about 300 games at once the partly filled hosts are still 8 of 27 (estimate: 8 builds with games at once), at 3,000 they are 8 of 196.
- **Money is not the main gain**: for 3,000 players it is $150 to $250 a month (estimate, §11). The main gains are that Fly's Machine limit and its Create rate (1 a second for the app) stop growing with every player, and that a game on a running host needs no Machine to start. How long a Machine takes to start is unmeasured; `/open` allows it 100 s today.
- **So why now:** only because it is cheapest before the first friend plays, while the lobby's `Games` is open in table #1260 anyway. It does not block the friends' release (question 1).

## 6. A host: its size, and how many games it takes

Measured (scripted games, so a floor):

| | Number |
|---|---|
| One whole scripted Mill | 996 engine requests, 5.6 to 6.5 s of CPU, a 4.1 MB engine log |
| A game as its own process | 60 MB resident when opened (28 private, 32 shared with the other games), 78 MB after the whole Mill (45 private) |
| The same games in one process | 18 to 20 MB added for each whole Mill; an opened table waiting for its phone, about 5 MB |
| A real game, Stas's 2.5-hour Mill | 3,452 requests, a log of 8 to 10 MB, about 10 s of CPU to replay; its peak memory is **not measured** |

- **Memory limits first.** Claude's estimate for a real game is 70 to 90 MB private (the part that grew, times the log's 2.4 or the requests' 3.5), so the budget is **100 MB a game**: 16 games are 1.6 GB of a 2 GB host, and 0.4 GB is left for the kernel, the shared pages and the host program. Not in the estimate because nobody measured it: the iroh endpoint of each game.
- **CPU is not the limit in play.** A real game is an estimated 20 to 30 s of CPU in 2.5 hours, 0.3% of a core, because the model calls run on the phone (0140). Sixteen are about 5%. Two shared vCPUs have a pooled baseline of 12.5%, so the host's burst balance grows while they play; one vCPU (6.25%) would leave it almost nothing. Hence 2 vCPUs.
- **CPU is the limit when stories open.** Opening from a save costs 0.15 to 6.4 s of CPU. A new Machine starts with 5 s of balance and is then held to its baseline. By Fly's page that already makes the longest story take about half a minute on today's Machine (computed, not measured). A host that has run ten minutes has about 50 s saved up, so on a running host an opening is not held back.
- **The size is two settings of the lobby** (memory, games a host), and the measurement on Fly (§14, row 5) sets them: `shared-cpu-2x`, 2 GB, $13.39 a month, 16 games, to start.

## 7. Where a game goes, and when hosts start and stop

1. The lobby picks the build as 0187 says, and looks in its book for hosts of that build that are younger than 12 hours and have a free seat.
2. It takes **the fullest** of them, so that emptier hosts run out and go. The seat is claimed in the same SQLite statement that today checks the cap, so two `/open` at once never take the last seat twice.
3. When none has room, the first asker writes a new host into the book as *starting* and creates its Machine; whoever asks meanwhile takes a seat on that one. So 16 players at once make one Create, not 16.
4. The lobby sends the game to the host (`POST /games`), and from there everything is today's: the game lays its story down, calls `ready`, and `/open` answers the phone.
5. **A host stops itself** when it has had no game for 5 minutes: it refuses further orders, exits, and Fly destroys it (`auto_destroy`, as now). Five minutes, and not none, so that a player who puts one story away and opens another finds the host still there. An order that meets a host on its way out is refused, and the lobby places it again.
6. `--max-tables` (8 to start) stays the one cap: there are never more hosts than tables.

## 8. What a crash touches

| What fails | Who is touched | What the player sees | What is lost |
|---|---|---|---|
| A game's process: a bug, a hang (its own 14-hour guard), memory | that game | the table stops answering; Continue opens the story on any host: "The connection failed and the last moment was lost. Everything before it is kept." | at most the beat in hand |
| The host program, or the host's memory runs out | its games, at most 16 | the same, for each | the same, for each |
| Fly moves or stops the host (it sends the stop signal first) | its games | each game stores its last piece and says `left`, as on a Machine today; Continue opens it where it was | nothing |
| The lobby, or a deploy of it | nobody in a game; someone opening one asks again | "Your story is safe, but it did not open. Give it a few minutes.", or nothing if the app asks again by itself | nothing |
| The relay | every cloud game, as today (0142) | the pause of a lost connection; after 30 minutes the games put themselves away | nothing |
| The lobby's volume | nobody in a game; nobody can open one | the same line | see §12: the list of stories is on that one volume |

- **No new words.** Every case ends in a line the saves design and the lobby already have, none of which blames the player. Would Vera get through this alone? Yes, she sees nothing new. The risk is a longer wait on "Opening your story…" after a lost host, which row 5 measures.
- **The herd after a lost host** is at most 16 phones asking the lobby within seconds. They make one Create (§7), or none where other hosts of the build have room. The cost is CPU: 16 ordinary stories are about 16 s of it, which a new host gets through in about a minute and a half; 16 of the longest would take about 13 minutes (computed from Fly's page, not measured). Those players would read the "did not open" line and find their story on the next try. If row 5 shows this, the cure is a setting: fewer games a host, or `performance` CPUs (2.5 times the price, which is still little more than half of today's for each game).
- **One writer a story** holds as the saves design has it: each opening writes its own folder, so a game that is slow to die harms nothing. The lobby starts a story again once the host says its process is gone, or Fly says the host is.
- **A host that does not answer the lobby** three times in a minute is taken down whole. That is blunt, and costs its players a Continue and no more.

## 9. Strangers on one host

Today each player's game is alone in a microVM. On a host they share a kernel, and this is a real step down (question 3). The phone makes the model calls (0140), so a tool call can come from a phone that lies, and the tools are what a stranger can reach. What stands between two games:

- **A process and a Unix user each.** The host program starts each game as its own user with its own folder, closed to the others, and gives it only its own order and pass. So a game that is broken into cannot read another's files or its environment without also breaking the kernel.
- **Nothing to steal that opens another game.** A game holds no S3 key (an upload form for its own folder), no Fly token, no lobby key, no ChatGPT token (R9). It shares the relay's token, which 0142 already treats as no secret, and the content, which is the same for everybody.
- **Its own iroh key**, so a phone reaches the game whose link it has, or nobody.
- **The host program answers only the lobby**, by a pass the lobby made for that host; a game is never given it.
- **A greedy game** slows the others on its host until it ends. When memory runs out the kernel ends the largest process, which is usually the one that grew, and the host program asks to be spared. Usually is not always.

## 10. The lobby: what stays and what changes

**Stays:** sign-up and accounts, stories and heroes, `/open` with its turn for each account and its refusals, one running table an account, the passes, `store`, `ready`, `hero` and `left`, deletion, the daily tidying, the build an app gets (0187), and the `Games` trait as table #1260 leaves it: `start(game, image)`, `ready`, `keep`, `runs`, `all`, `stop`.

**Changes:**

| Where | What |
|---|---|
| `crates/nat20-lobby/src/fly.rs` | keeps what speaks to Fly (create, list, destroy a Machine), now for hosts: `nat20 host`, 2 vCPUs, 2 GB |
| a new `hosts.rs`, the `Games` the cloud uses | `start`: a seat, a host when there is none, then `POST /games`. `runs` and `stop` ask the host; Fly is asked only when the host is silent. `all` lists the hosts' games |
| `book.rs` | a `hosts` table (Machine, build, since when, starting or running) and the host on each row of `tables`; the claim of §7 |
| `open.rs` `tidy` | also: a host Fly has and the book does not is destroyed; a host the book has and Fly does not gives its seats back |
| a new `host.rs`, `nat20 host` in `nat20-cli` | the host program: starts, stops and lists games, passes the stop signal on, goes when empty |
| `machine.rs`, `pieces.rs`, the table, the engine | **nothing** |

**Contract first (Rule 1).** The lobby now calls a host, where until now only the Machine called the lobby. Three routes on Fly's private network, in `nat20-seat-contract::machine`, with a fixture `contract/seat/lobby/host.jsonl` and a line in `contract/CHANGELOG.md`: `POST /games` (the `GameOrder` and the game's pass; refused when the host is full or leaving), `GET /games` (the tables whose process lives), `DELETE /games/{table}` (answers once the process is gone, ended by force after the 90 s of today). Protocol §10.2 says "a game's process" where it says "a Machine of its own", and gains these. The phone's wires and the game's four calls do not change, so no app changes.

## 11. Cost

**How many games at once thousands of players make** (estimate; nobody has played yet): 3,000 players who each play two evenings a week of 2.5 hours are 15,000 game-hours a week, which is 90 games at once on average and about 300 in the evening. So the column of 300 is the size of *thousands of players*, and the column of 3,000 is tens of thousands. In a month those 3,000 players are about 65,000 game-hours: **about $330 today, and $75 with full hosts**, or up to $180 when eight builds each keep a partly filled host running all month.

Fly's list prices in `iad`; a game-hour is one game running for an hour. The 300 and 3,000 columns are that many games held **around the clock for a month**, a ceiling: an evening peak of 8 hours is a third of it. Hosts are counted as games / 16, plus 8 partly filled ones for the builds in play (estimate).

| | Friends: 50 game-hours a month | 300 games at once | 3,000 games at once |
|---|---|---|---|
| Today, a 512 MB Machine a game ($0.0051 a game-hour) | $0.25 | 300 Machines, $1,107 | 3,000 Machines, $11,070 |
| **B: hosts of 16 ($0.0011 a game-hour when full)** | $0.95 (each game alone on a host) | 27 hosts, $362 | 196 hosts, $2,624 |
| A: hosts of about 32 (estimate) | $0.95 | 18 hosts, $241 | 102 hosts, $1,366 |
| Beside either: relay, lobby, S3 | $2.19, cents, cents | two relays, $4; S3 about $46 | about eight relays, $18; S3 about $460 |

S3 is one upload a beat (105 in the 2.5-hour Mill) at AWS's list price as Claude recalls it, $0.005 for 1,000, not checked today. Traffic through the relay (pictures, $0.02 a GB) is unmeasured. Fly's 40% reservation discount is left out.

## 12. What breaks next, at about what number, and what to do then

None of this is work for now. Each line names its signal.

| Part | Holds until about | Then |
|---|---|---|
| **Fly's Machine limit** (Stas's account: 3; stopped Machines count) | **20, as already asked, is right for friends** under either design: relay, lobby, a Machine for each older set of wires friends' apps still use (0187), and a host for each game | ask Fly for 50, which their staff [name as the default](https://community.fly.io/t/is-the-maximum-of-50-machines-correct/26432), before the first strangers: that holds about 300 games at once. About 250 at 3,000, by mail to Fly, who [run far larger accounts](https://community.fly.io/t/scaling-fly-io-machines-quota-is-10k-containers-possible/27302). Today's design would need about 350 and 3,500 |
| **The relay** (one 256 MB Machine, 1,000 connections at most, two a game) | 250 games at once, its soft limit; or its first outage in play | a second relay. A link names its relay (`via`), so no wire changes, and iroh's own advice is [two](https://docs.iroh.computer/deployment/dedicated-infrastructure.md) |
| **The lobby's book on one volume** | not a matter of load: 3,000 games at once are under 10 writes a second (estimate). It is one disk, and the only copy of who has which story | before the first strangers, copy the SQLite file to S3 as it changes. A second lobby with Postgres ($40.80 a month) only when one Machine cannot answer, far past 3,000 |
| **The lobby restarting at every deploy** | friends: an opening now and then is asked again | at about one opening a second: the lobby finishes the openings it has before it stops |
| **One partly filled host a build** | a third of all host-hours in a week spent on hosts with one game while another host runs, or the Machines that keep images plus the hosts at 80% of Fly's limit, or a host's start being what players wait for | builds as folders a host fetches (§4, option 2). A new game could instead join a running host of an older build, which weakens R7 (question 2) |
| **Memory a game** | the hosts' bill past about $500 a month | measure real games, then games in one process (A) for about half the hosts |
| **Fly's Create rate** (1 a second an app) | 16 new games a second, past 25,000 at once; today's design meets it near 3,000 | a second app for hosts |
| **S3** | no limit in sight; it is a bill (§11) | a piece for several beats when the player is reading, if the bill asks for it |

## 13. Weaknesses of this proposal

1. It adds a program that can fail for 16 games at once, to save money nobody spends yet (§5).
2. Sixteen games and 100 MB are estimates from scripted games on another CPU. A real game's peak, the iroh endpoint and Fly's shared CPU are unmeasured; row 5 may halve the number.
3. The herd on a new host can be slow on shared CPUs (§8).
4. B uses about twice A's memory for each game.
5. One kernel for strangers, where today there is a microVM each (§9).
6. The lobby now calls into a host; until now nothing called a game's Machine. One more direction to keep working and to guard.
7. The kernel, not we, chooses which process dies when a host runs out of memory.
8. At friends' scale a game alone costs 1.8 cents an hour and not 0.5, because the host is sized for sixteen.

## 14. Rows of work, in order

Each row names its lowest layer (decision 0080).

| # | Row | Touches | Size | Lowest test layer |
|---|---|---|---|---|
| 1 (CON-168) | The host wire: three routes, protocol §10.2, fixture, changelog, `xtask gen` | `nat20-seat-contract`, `contract/` | S | no model: the fixture |
| 2 (CON-169) | `nat20 host`: a process, a user and a folder a game; stop; list; the stop signal passed on; gone when empty | new `crates/nat20-lobby/src/host.rs`, `nat20-cli` | M | no model: real `nat20 game` processes on this machine. One killed, the others play on; a stop signal, every story put away; a game cannot read its neighbour's folder |
| 3 (CON-170) | The lobby places games: hosts in the book, the seat claim, one Create for many askers, a silent host, tidying | `hosts.rs`, `fly.rs`, `book.rs`, `open.rs`, `nat20-cli` `cloud.rs` | L | no model, against the pretended Fly and S3 (`tests/cloud`): two accounts share a host; the 17th game makes a second; a deploy leaves the first host's games and sends new ones to a host of the new image; an old app's game goes to its own build's host; 16 players of a lost host make one Create and every story opens |
| 4 (CON-171) | Deploy files and the pages of §15 | `deploy/fly/lobby/README.md`, docs | S | no model: the Create request as `tests/fly.rs` reads it |
| 5 (CON-172) | Measure on Fly: a host's start and a game's start on a running host; memory with 4, 8 and 16 real games; a full host killed and its 16 stories opened; the CPU balance. It sets the two settings | one page of numbers in this design | S | a live run smaller than the exit run, on Stas's account once its limit is 20 |

Rows 1 to 4 need nothing in the cloud. Claude's guess is 4 PRs.

## 15. What this changes elsewhere

| Where | What |
|---|---|
| `cloud-host-fly-design.md` | title and §1: a host, not a Machine a game; §3: the caps and tidying of §7 and §10; §6: the table of §11. §2 (records), §4 as table #1260 writes it, §5 and §8 stand, reading "host" for "game Machine" |
| Decision 0141 | status: the host part superseded by 0191; records in S3 stand |
| `saves-design.md` §6 | "Machine" reads "game's process" or "host"; the one-writer line as in §8 here |
| `contract/protocol.md` §10.2 | row 1 |
| `cloud-deploy-spec.md` | no requirement changes. R4's test runs its two tables on one host; R7 holds as written |
| `cloud-deploy-design.md` §2.9 | stays superseded. A host a build is its generations with nothing to hand over, since the lobby is a server of its own and a phone finds its game by key |
| Tasks CON-77, CON-78, CON-100, CON-150 | their notes name a Machine a game; the new rows say what replaces it |
| **Table #1260** (0187) | merges as it is and waits for nothing here. `start(game, image)` is what placement needs, and `keep` stays. Its Machines that only keep an image go with option 2 of §4, if that ever comes |
| `docs/decisions/README.md` | the row for 0191, in the PR that carries these two files |

## 16. The questions, answered

Stas accepted the design as written on 2027-01-02, so each recommendation below holds.

1. **Now, or after the friends' release?** Today's design carries friends, and this one changes nothing they would see. Recommendation: rows 1 to 4 now, after table #1260 merges and before the first TestFlight game, so that no friend's story ever runs on a layout that is about to change; row 5 with the cloud's first live run. If the friends' date is at risk, this waits and loses nothing.
2. **May a new game sit down at a running host of an older build** that its app can talk to? It would let friends share a host today, and a fix would then reach the next table only when no such host is running, which is less than R7 promises. Recommendation: no. Keep "every merge serves the next table", and accept a host a game at friends' scale.
3. **Strangers' games on one kernel**, each its own process and user, where today each has a microVM (§9). Recommendation: accept. A game holds nobody's ChatGPT token and no key to anything but its own folder, and what a break-in would have to get through is the Linux kernel.
