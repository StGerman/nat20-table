# Cloud deploy: product spec

- **Status:** Accepted (Stas's `/lgtm` on table #775, 2026-12-14). Changed 2026-12-29: Stas put saves into v1 (card, 21:39Z); how they work is `docs/design/saves-design.md`, Proposed.
- **What this page is:** the product requirements for cloud deploy: who it is for, what they get, how we know it worked. It says *what*, never *how*. The host, its provider and the build are design (Stas, 2026-12-14); the requirements name a provider only where Stas chose one (S3 in R8, decision 0141).
- **Builds on:** `docs/scope/cloud-deploy-scope.md` (scope and exit rows), the designs that meet this page: `docs/design/cloud-host-fly-design.md` (decision 0141, host and records), `docs/design/agents-on-device-design.md` (decision 0140, the model call), decision 0139 (sign-in), and what is left of `docs/design/cloud-deploy-design.md` and decision 0128. Rows: `tasks/cloud-deploy/`, CON-73 to CON-82 and CON-94 to CON-100. The exit rows stay the scope's (§8).

## 1. Problem

Today a game of Fine Print runs only on Stas's Mac, on his home network, and only he can open a table. A friend with an iPhone cannot play unless Stas is home, his Mac is awake and he starts the table for them. That blocks the v1.0 goal: a stranger can play it (objective Play), so that people other than Stas can be won over to build the game. Every evening a friend cannot play is an evening of feedback lost, and every game Stas must start by hand is his time, which is the project's scarcest input.

## 2. Users

| Who | What they have | What they need |
|---|---|---|
| **The friend** (primary; litmus: Vera) | An iPhone, the Fine Print app from the App Store, their own ChatGPT plan. No Terminal, no D&D, no patience for jargon | Open a game on their own, from anywhere, at any hour, and not lose it to something they did not do |
| **Stas, the operator** | SSH to the host, the runs repo | Know who plays and how far they get; ship a merge without ending anyone's game; spend no time on the host in a normal week |
| **A writer or engineer who merges** (later contributors) | A merged PR | See their change at a real table within minutes |

Who gets in at v1.0: friends and family. Anyone who has the app may sign up; there is no allow-list and no design for traffic (Stas, 2026-12-12).

## 3. Goals

1. **A friend plays alone.** A friend installs the app from the App Store, signs up and is in a game with no help from Stas and no Mac of his switched on.
2. **Several games at once.** Two or more people play at the same time on the same service, each on their own ChatGPT plan, with no effect on each other's game.
3. **Merges ship without ending games.** Every merge to main is live for the next new table within minutes; no deploy ends or disconnects a game in play.
4. **Stas knows who plays.** Each game is tied to an account, so Stas can see who played, how often and how far, and every game's record is kept off the server.
5. **Nothing secret leaks.** The server never holds a player's ChatGPT token, and no token of any kind reaches a run record or a log.

## 4. Non-goals

| Not in this milestone | Why |
|---|---|
| Several saves of one story, going back to an earlier moment, moving a story between a Mac and the cloud | A task of its own in the backlog, CON-145 (Stas, 2026-12-29) |
| All-AI games in the cloud | The server holds no ChatGPT token (0105); all-AI runs stay on Stas's Mac |
| Scaling: more than one server, autoscaling, regions | Friends and family; traffic is "a good problem to solve later" (Stas) |
| Passwords, profiles, any use of the account beyond telemetry | The account exists only to know who plays |
| Languages other than English and Russian; Android, web, the Mac app as a cloud client | iPhone first; Korean maybe later |
| App Store submission, privacy policy page, landing page | The store-readiness check, owned by Rozalia, after the New Year (Stas, 2026-12-15); this milestone feeds it the data list |
| A second human at one table | Demo scope |

## 5. User stories

The friend:

1. As a friend, I want to sign up with one tap and no password, so that I start playing in under a minute.
2. As a friend, I want the game to open in my phone's language (English or Russian) and to switch it in Settings, so that I never hunt for a language menu.
3. As a friend, I want to be told before my first game, in one plain line, that the game is recorded with my account to improve it, so that nothing is done behind my back.
4. As a friend who locked the phone to make tea, I want to come back to the same game, so that a short break costs me nothing.
5. As a friend who left a story for a day or a month, I want to go on with it, so that I don't lose it by living my life.
6. As a friend who reinstalled the app or picked up another device, I want my stories back, so that I am not shut out of them.
7. As a friend who finds the service full, I want to be told it is busy and to try later, never that I did something wrong.
8. As a friend, I want to delete my account from the app, so that I can leave cleanly.

Stas:

9. As Stas, I want to list accounts, open tables and their states over SSH, so that I see who plays without a dashboard.
10. As Stas, I want every merge to reach the server on its own, so that I never deploy by hand.
11. As Stas, I want every ended game's record in the private runs repo, so that analysis never depends on the server's disk.

## 6. Requirements

### P0: must have

| # | Requirement | Acceptance |
|---|---|---|
| R1 | **One sign-in**: the player signs in once, and that one sign-in both makes their account and lets the phone use their ChatGPT plan. Decided by Stas, 2026-12-14: the server takes the ChatGPT sign-in's ID token at sign-up and exchanges it for our own account token; Sign in with Apple is added as a second option only if App Review asks for it under guideline 4.8 | A valid sign-in makes one account (a second sign-in finds the same one); a forged, expired or replayed token is refused; the ChatGPT access token never reaches the server; no password exists anywhere |
| R2 | **Open a table from the app** in English or Russian, chosen from the phone's languages, switchable in Settings for the next table | Given a signed-up friend, when they open a table, then they are seated in the chosen language; Russian is the default only when Russian is the phone's first language |
| R3 | **Many stories, one running table per account** (proposed 2026-12-29 with saves, `docs/design/your-stories-design.md`; was one open table) | Given a running table, when the same account continues that story from any device, it gets that table back; when it opens another story, the first is saved and its table stops before the second starts |
| R4 | **Several tables in parallel** on one service | Two live tables give the same rolls as each would alone; neither slows or breaks the other |
| R5 | **Encrypted connection** from the app to the server | The app connects over TLS to a name with a valid certificate; a home-network table on Stas's Mac still works |
| R6 | **A left story is saved and waits with no time limit** (changed 2026-12-29): with no player connected for 30 minutes the table stops, and the story goes on when the player comes back | A lock or a dropped connection inside 30 minutes is a pause. Past it the table stops and its story opens later at the same turn, or at the start of its scene when a merge has changed the rules. A table lost with its host costs at most the beat in hand. Before v1.0 a save that a new build cannot read is deleted, and the player is told both versions (Stas, 2026-12-29); what holds after v1.0 is question 2 of §10 |
| R7 | **Deploys never end a game**: every merge to main serves the next new table within minutes | With a game open, a merge is deployed; the game goes on, its reconnects still work, and the next new table runs the new build |
| R8 | **Game records off the server**: every table's record leaves the server during play, secret-scanned, into private storage under its account (Stas, 2026-12-14: S3; decision 0141); a chunk the scan refuses is held for Stas | Each record ends up stored or held, never lost and never sent unscanned, even when the game's machine dies mid-game; a held chunk is listed for Stas and never retried; a failed upload retries on its own; deleting the account deletes its records and saves, and deleting a story deletes that story's |
| R9 | **No secrets on the server or in records**: the server refuses a ChatGPT token; no token or identity token appears in records or logs | Test over records and logs; the cloud server refuses to start with a ChatGPT token configured |
| R10 | **Admin stays private**: listing and stopping tables and listing accounts work only from the server itself (over SSH) | No admin request succeeds from the internet |
| R11 | **Delete account** in the app's Settings (App Store guideline 5.1.1(v)) | After deletion the account and its token are gone; old records keep only an opaque id |
| R12 | **Plain words for every refusal and ending**: busy, signed out, the last moment lost, a scene that starts again, a story that a new version cannot open, a story that did not open, unknown error | Vera (fallback) reads every line in English and stops nowhere; no line blames the player |
| R13 | **Game telemetry is the account id only.** The account record itself holds the sign-in's user id, email, display name, last seen and tables opened; only the opaque account id goes into game records, traces and logs | The record-and-log scan of R9 finds no sign-in user id, email or display name |

### P1: nice to have

| # | Requirement | Why it can wait |
|---|---|---|
| R14 | A rate limit on sign-up and open-table per address | Friends and family; the per-account and per-server caps already stop an accident |
| R15 | Rollback by deploying a previous build | A forward fix through the same pipeline works too |
| R16 | A per-week summary for Stas (accounts, games, how far they got) from the runs repo | `nat20 accounts` and the runs repo answer it by hand |

### P2: future, designed not to block

- The table as a serverless process (what is left of CON-93).
- A second server when the cap is hit more than once a week.
- Sign-in on Android or the web, when the app reaches them.
- Korean and other languages.

## 7. Success metrics

Targets are Claude's proposal, sized for the first cohort, Stas's family of 3 to 5 people (Stas, 2026-12-15), for Stas to confirm (question 1). Each row names its source; first read 30 days after the App Store release, then monthly.

| Kind | Metric | Target | Source |
|---|---|---|---|
| Leading | Family members who sign up (not Stas) | 3 in 30 days | Accounts list |
| Leading | Sign-up to first table opened | 90% of accounts open a table | Accounts list (`tables_opened`) |
| Leading | Open-table refusals (`host_busy` or an error) | under 5% of open-table requests | Server log |
| Leading | Games ended or disconnected by a deploy | 0 | Run records (end reason) |
| Lagging | Family members who reach the end of Mill scene 3 | 2 in 30 days | Records in S3 |
| Lagging | Family members who come back for a second game within 14 days | 2 | Records in S3 |
| Leading | Stories that open at their exact turn, at their scene's start, or not at all | counted, no target (added 2026-12-29) | Lobby's record of openings |
| Lagging | Weeks with zero hours of Stas's time on the host | 3 of 4 | Stas, once a month |
| Guard | Secrets or identity fields found in a record or log | 0, ever | R9/R13 scan |
| Guard | Stories lost, for any reason but deletion | 0, not counting a merge that breaks saves on purpose (replaces "games ended by the idle limit", 2026-12-29) | Lobby's record of openings; players telling Stas |

Vera litmus: would Vera get through this alone? **Yes, with one risk.** Sign-up is one sign-in, the ChatGPT one she needs anyway, and the words are checked (R12). The risk is that sign-in page itself: it is OpenAI's, in English, and asks her to allow "Fine Print" to use her plan. Vera's read of the sign-up screen (scope exit row 7) must cover it. If Apple's sign-in is ever added (R1), she meets two sign-ins in a row and may read it as being asked twice.

## 8. Acceptance: the exit

The milestone's exit is scope §4, rows 1 to 11; each names its lowest layer (decision 0080). In product terms: tests with no model cover R1 to R11 and R13 (rows 1 to 6 and 11; row 5's scan of records and logs also looks for the sign-in user id, email and display name, which CON-73 adds); Vera covers R12 (row 7); Stas plays Mill scene 1 on his phone away from home while a merge deploys under him (row 8); the all-AI half runs on his Mac at the same commit (row 9); last, a friend who is not a developer installs from the App Store plays scene 1, leaves, and goes on another day while a second table runs (row 10). Row 11, saves, passes before row 8.

## 9. Phases and dependencies

1. **Contract and server** (CON-73, CON-75, then CON-74, CON-76, CON-77): sign-up, open-table, TLS link, idle limit, records off the server, deploys that keep games. Waits on CON-56 (TypeScript leaves; partial).
2. **The server itself** (CON-78, CON-100): Fly and S3 as code, the reconciler, caps and spending alerts (0141).
3. **The app** (CON-79, CON-80): TLS link, sign-up, deletion, language, the lines.
4. **Russian at the Rust table** (CON-82): any time after CON-56.
5. **Saves** (2026-12-29; rows after Stas accepts `docs/design/saves-design.md`): the table's save first, which needs none of the above, then the cloud's, after phase 2.
6. **Exit** (CON-81): rows 8 to 10. Row 10 also waits on the agents on the phone (CON-94 to CON-99, 0140), the App Store release and OpenAI's answer to the interest form; the last two belong to the store-readiness owner, Rozalia.

## 10. Open questions for Stas

1. **Success targets** in §7: accept, or give your own? Recommendation: accept as a first bar and revisit after the first 30 days. Non-blocking.
2. **Old saves after v1.0:** may a merge still delete a friend's story? Stas, 2026-12-29: perhaps, not certain. To be decided before v1.0 ships.

Decided:

- **Saves are in v1** (Stas, 2026-12-29, on a card): a left story has no time limit and survives a server failure, and v1 ships later for it. Old builds are not kept for old stories, and before v1.0 a save that a new build cannot read is deleted. Not chosen: a Machine put to sleep on Fly, and the end after 30 minutes.
- **Sign-in** (Stas, 2026-12-14, decision 0139): the ChatGPT sign-in only, its ID token exchanged at sign-up for our account token; the server checks the token's signature against OpenAI's keys, its issuer, its audience against the client id the app was issued, its expiry and a single-use nonce it issued. Sign in with Apple is added only if App Review asks under guideline 4.8. Supersedes 0128's sign-up part.
- **Host and design** (Stas, 2026-12-14, decisions 0140 and 0141; the regions 2026-12-15): the agents run on the phone and the tools, engine and loop stay on the server (`docs/design/agents-on-device-design.md`); one Fly Machine per game in region `iad`, strangers' records in S3 `us-east-1` by account (`docs/design/cloud-host-fly-design.md`). Supersedes 0128's host and deploy parts. OpenAI's terms §3.1 are answered by the agents on the phone, and Stas filed OpenAI's interest form for a remotely hosted app on 2026-12-14.
- **Traces of strangers' games** stay off Langfuse (0141).
- **Store-readiness owner** (Stas, 2026-12-15): Rozalia, after the New Year. It gates row 10: the App Store release, the privacy policy and OpenAI's answer to the interest form.
- **The first cohort** (Stas, 2026-12-15): Stas's family, 3 to 5 people.
