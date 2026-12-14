# Cloud deploy: product spec

- **Status:** Proposed. Waits for Stas's `/lgtm`.
- **What this page is:** the product requirements for cloud deploy: who it is for, what they get, how we know it worked. It says *what*, never *how*. The host, its provider and the build are design, discussed separately (Stas, 2026-12-14); nothing here names a provider.
- **Builds on:** `docs/scope/cloud-deploy-scope.md` (scope and exit rows), `docs/design/cloud-deploy-design.md` and decision 0128 (one design that meets this page; its host section reopens in the design discussion). Rows: `tasks/cloud-deploy/`, CON-73 to CON-82. The exit rows stay the scope's (§8).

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
| Saving a game and resuming it later | Out of the Demo scope; a game that is left idle past the limit ends |
| All-AI games in the cloud | The server holds no ChatGPT token (0105); all-AI runs stay on Stas's Mac |
| Scaling: more than one server, autoscaling, regions | Friends and family; traffic is "a good problem to solve later" (Stas) |
| Passwords, profiles, any use of the account beyond telemetry | The account exists only to know who plays |
| Languages other than English and Russian; Android, web, the Mac app as a cloud client | iPhone first; Korean maybe later |
| App Store submission, privacy policy page, landing page | The store-readiness check, owned by Stas or Rozalia (roadmap); this milestone feeds it the data list |
| A second human at one table | Demo scope |

## 5. User stories

The friend:

1. As a friend, I want to sign up with one tap and no password, so that I start playing in under a minute.
2. As a friend, I want the game to open in my phone's language (English or Russian) and to switch it in Settings, so that I never hunt for a language menu.
3. As a friend, I want to be told before my first game, in one plain line, that the game is recorded with my account to improve it, so that nothing is done behind my back.
4. As a friend who locked the phone to make tea, I want to come back to the same game, so that a short break costs me nothing.
5. As a friend who left for longer than the idle limit, I want one plain line saying the table was put away and that I can open a new one, so that I am never blamed or confused.
6. As a friend who reinstalled the app or picked up another device, I want my open game back, so that I am not shut out of it.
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
| R1 | **One sign-in**: the player signs in once, and that one sign-in both makes their account and lets the phone use their ChatGPT plan. Proposed (question 6): the server takes the ChatGPT sign-in's ID token at sign-up and exchanges it for our own account token; Sign in with Apple is added as a second option only if App Review asks for it under guideline 4.8 | A valid sign-in makes one account (a second sign-in finds the same one); a forged, expired or replayed token is refused; the ChatGPT access token never reaches the server; no password exists anywhere |
| R2 | **Open a table from the app** in English or Russian, chosen from the phone's languages, switchable in Settings for the next table | Given a signed-up friend, when they open a table, then they are seated in the chosen language; Russian is the default only when Russian is the phone's first language |
| R3 | **One open table per account**; asking again returns it | Given an open table, when the same account asks for a table from any device, then it gets that table back, not a second one |
| R4 | **Several tables in parallel** on one service | Two live tables give the same rolls as each would alone; neither slows or breaks the other |
| R5 | **Encrypted connection** from the app to the server | The app connects over TLS to a name with a valid certificate; a home-network table on Stas's Mac still works |
| R6 | **Idle limit of 30 minutes**: a table with no player connected for 30 minutes ends and its record is saved | A lock or a dropped connection inside 30 minutes is a pause; past it the table ends, its record is uploaded, and the friend sees one plain line on next open |
| R7 | **Deploys never end a game**: every merge to main serves the next new table within minutes | With a game open, a merge is deployed; the game goes on, its reconnects still work, and the next new table runs the new build |
| R8 | **Game records off the server**: every ended table's record is either uploaded to the private runs repo or, if the secret scan refuses it, held on the server for Stas | Each ended record ends up uploaded or held, never lost and never sent unscanned; a held record is listed for Stas and never retried; a failed upload retries on its own |
| R9 | **No secrets on the server or in records**: the server refuses a ChatGPT token; no token or identity token appears in records or logs | Test over records and logs; the cloud server refuses to start with a ChatGPT token configured |
| R10 | **Admin stays private**: listing and stopping tables and listing accounts work only from the server itself (over SSH) | No admin request succeeds from the internet |
| R11 | **Delete account** in the app's Settings (App Store guideline 5.1.1(v)) | After deletion the account and its token are gone; old records keep only an opaque id |
| R12 | **Plain words for every refusal and ending**: busy, signed out, put away after idle, closed for an update, unknown error | Vera (fallback) reads every line in English and stops nowhere; no line blames the player |
| R13 | **Game telemetry is the account id only.** The account record itself holds the sign-in's user id, email, display name, last seen and tables opened; only the opaque account id goes into game records, traces and logs | The record-and-log scan of R9 finds no sign-in user id, email or display name |

### P1: nice to have

| # | Requirement | Why it can wait |
|---|---|---|
| R14 | A rate limit on sign-up and open-table per address | Friends and family; the per-account and per-server caps already stop an accident |
| R15 | Rollback by deploying a previous build | A forward fix through the same pipeline works too |
| R16 | A per-week summary for Stas (accounts, games, how far they got) from the runs repo | `nat20 accounts` and the runs repo answer it by hand |

### P2: future, designed not to block

- Saves, then a game that survives a deploy or a day (0128's revisit).
- A second server when the cap is hit more than once a week.
- Sign-in on Android or the web, when the app reaches them.
- Korean and other languages.

## 7. Success metrics

Targets are Claude's proposal for Stas to confirm (question 2). Each row names its source; first read 30 days after the App Store release, then monthly.

| Kind | Metric | Target | Source |
|---|---|---|---|
| Leading | Friends who sign up (not Stas) | 5 in 30 days | Accounts list |
| Leading | Sign-up to first table opened | 90% of accounts open a table | Accounts list (`tables_opened`) |
| Leading | Open-table refusals (`host_busy` or an error) | under 5% of open-table requests | Server log |
| Leading | Games ended or disconnected by a deploy | 0 | Run records (end reason) |
| Leading | Games ended by the 24-hour limit on an old build | counted; expected 0 at a 2-hour game | Run records (end reason) |
| Lagging | Friends who reach the end of Mill scene 3 | 3 in 30 days | Runs repo |
| Lagging | Friends who come back for a second game within 14 days | 2 | Runs repo |
| Lagging | Weeks with zero hours of Stas's time on the host | 3 of 4 | Stas, once a month |
| Guard | Secrets or identity fields found in a record or log | 0, ever | R9/R13 scan |
| Guard | Games ended by the idle limit while the player was still there | 0 reported | Players telling Stas |

Vera litmus: would Vera get through this alone? **Yes, with one risk.** Sign-up is one sign-in, the ChatGPT one she needs anyway, and the words are checked (R12). The risk is that sign-in page itself: it is OpenAI's, in English, and asks her to allow "Fine Print" to use her plan. Vera's read of the sign-up screen (scope exit row 7) must cover it. If Apple's sign-in is ever added (R1), she meets two sign-ins in a row and may read it as being asked twice.

## 8. Acceptance: the exit

The milestone's exit is scope §4, rows 1 to 10, unchanged; each names its lowest layer (decision 0080). In product terms: tests with no model cover R1 to R11 and R13 (rows 1 to 6; row 5's scan of records and logs also looks for the sign-in user id, email and display name, which CON-73 adds); Vera covers R12 (row 7); Stas plays Mill scene 1 on his phone away from home while a merge deploys under him (row 8); the all-AI half runs on his Mac at the same commit (row 9); last, a friend who is not a developer installs from the App Store and plays scenes 1 and 3 while a second table runs (row 10).

## 9. Phases and dependencies

1. **Contract and server** (CON-73, CON-75, then CON-74, CON-76, CON-77): sign-up, open-table, TLS link, idle limit, records off the server, deploys that keep games. Waits on CON-56 (TypeScript leaves; partial).
2. **The server itself** (CON-78): waits on the host design discussion (question 1).
3. **The app** (CON-79, CON-80): TLS link, sign-up, deletion, language, the lines.
4. **Russian at the Rust table** (CON-82): any time after CON-56.
5. **Exit** (CON-81): rows 8 to 10. Row 10 also waits on the App Store release and a read of OpenAI's terms for calls a server composes and a player's device sends; both belong to the store-readiness owner.

## 10. Open questions for Stas

1. **Host and design.** This page names no provider. The accepted design (§3, 0128) names AWS EC2 by Terraform; the requirements above need only one always-on Linux machine that holds long WebSocket connections and several processes. Recommendation: discuss it in its own design pass before CON-78 starts; a serverless or functions platform (Vercel and the like) is ruled out by R4 and R7, any plain VM fits. Also for that pass: OpenAI's Sign in with ChatGPT terms §3.1 say plan requests "must originate from the user's local runtime or a remote runtime only that user controls"; a hosted table composes them and the phone sends them, so whether a shared host fits those words decides the host's shape (design §2.11). Blocking for CON-78, and for the exit.
2. **Success targets** in §7: accept, or give your own? Recommendation: accept as a first bar and revisit after the first 30 days. Non-blocking.
3. **Who is the first cohort?** Recommendation: you name 3 to 5 friends before row 10, so the §7 targets have people behind them. Non-blocking until row 10.
4. **Traces of strangers' games** to Langfuse: on or off? A trace carries the player's typed lines, the Narrator's prompts and hidden scene data (design §2.10), so it is a third party seeing player content, not just the account id. Recommendation: off for strangers' tables (the design's one flag) until the privacy policy names Langfuse; the run record in the private runs repo already holds what analysis needs. Non-blocking.
5. **Store-readiness owner**: you or Rozalia, and by when? It gates row 10 (App Store release, privacy policy, OpenAI's terms). Recommendation: name one person now, so row 10 has a date. Blocking for the exit only.
6. **Sign-in: ChatGPT only, or Apple and ChatGPT?** The accepted design (§2.1, 0128) signs up with Apple, then the player signs in to ChatGPT as well. The app already asks OpenAI for `openid profile email`, so the ChatGPT ID token can make the account (OpenAI's terms allow using the sign-in to "authenticate users, establish or link accounts"; tokens may be stored only on the user's side, and the server keeps none). Costs: the app signs in as a dynamically registered client, so the server cannot pin the token's audience to one client id and a token for the same person minted for another app would also pass; and App Review may ask for a privacy-preserving second login under 4.8 (the exception for a client of a specific third-party service probably fits). Recommendation: ChatGPT only; add Apple only if App Review asks. A yes supersedes 0128's sign-up part in the design pass.
