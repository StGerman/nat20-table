# Cloud deploy, with several tables in parallel: scope

Status: Accepted by Stas, 2026-12-12 (his `/lgtm` on table #718; rows CON-73 to CON-82). Drafted 2026-12-12 on main 5cecc6a by Yan at Stas's ask (2026-12-12 08:21Z, in the dependency-map thread: «Ok for all recommendation»). No number (decision 0085). Rows came after both merged (tables #733, #735). Revised 2026-12-12 after Stas's answers to §8 (11:27Z), kept in §8 with each question. Changed 2026-12-29: Stas put saves into v1 (§2 item 8, §4 rows 3, 10 and 11); their design is `docs/design/saves-design.md`, Proposed.
Inputs: `docs/roadmap.md` ("Order now", v1.0 needs; "Later": cloud deploy, no doc, no folder); the OKR draft's objectives Play (a stranger can play it) and Scale; `docs/design/rust-table-design.md` §5.3 and §5.4; decision 0105. The system design is `docs/design/cloud-deploy-design.md` with decision 0128, both Accepted, merged in the same PR as this scope (one concern: the milestone's design pass); §7 lists what it must answer.
Order: after the cutover. CON-55 (table #713, open) and CON-56 gate every change to table code; this milestone builds on the Rust table only.

## 1. Goal

A friend with only the Fine Print app from the App Store signs up and opens their own table and plays from anywhere, on a server that is always on and holds several tables at once, with no Mac of Stas's in the room. A story they leave waits for them with no time limit (added 2026-12-29).

## 2. In

Checked on main 5cecc6a. What exists:

- `nat20 serve` is one `axum` process holding many tables by id (`/table/{id}/seat`, `/relay`, `/art`), each game's engine on its own OS thread (rust-table design §5.3; `crates/nat20-table/src/server.rs`).
- A table is opened only by `nat20 new` on the same machine: `/admin` answers loopback only, with the token in `~/.nat20/server.json` (server.rs line 524).
- The server reads adventures, prompts and pregens from a checkout (`--repo`) and writes run folders to `<repo>/runs` (server.rs lines 74 to 76; `crates/nat20-cli/src/main.rs` lines 155 to 171).
- A table seated by a phone holds no ChatGPT token: the phone relays every model call (decision 0105). The server can still read one for all-AI tables (`NAT20_CHATGPT_TOKEN_FILE`, `DirectTransport`), which stays on Stas's Mac; the cloud profile refuses it (row 5).
- The app speaks `ws://` only (nat20-app `Packages/TableKit/Sources/TableLink/TableLink.swift` lines 45 and 69; `NSAllowsLocalNetworking` in `ios/FinePrint/project.yml`). The link is `fineprint://table?host=…&port=…&token=…[&relay=…]&table=…` (`crates/nat20-table/src/link.rs`) and names no scheme.
- A relay drop pauses a table with no time limit (0105). A server restart ends every table; there is no save.
- `nat20-dev runs upload` sends run folders to the private runs repo (table #702).

What ships:

1. **One cloud host** on AWS EC2, set up by Terraform, running `nat20 serve` from a build of main with the content of the same commit beside it, always on. Many tables per process. No ChatGPT token on the host.
2. **TLS**: the app reaches the host over `wss://` on a name with a valid certificate. The link says when a table is TLS; the app builds `wss://` for it and keeps `ws://` for a home-network table. App change and table change.
3. **Sign-up and a table opened from the app**: the player signs up once (Sign in with Apple, design §2.1), then the app asks the host for a new table in the phone's language (English or Russian; any other falls back to English), which the player can switch in the app's Settings, and sits down at it. The account is for telemetry: who plays, how often. One open table per account, a cap per host; no allow-list. Account deletion in the app.
4. **Idle limit**: a table with no seat and no relay for longer than the limit stops, and its story is saved (item 8; until 2026-12-29 the game ended here). A locked phone inside the limit is still a pause (0105).
5. **Runs kept off the host**: every ended table's run folder goes to the private runs repo, with the upload's secret scan; nothing a run needs stays only on the host.
6. **Continuous deployment with hot reload**: every merge to main reaches the host within minutes as a new generation that takes all new tables; older generations keep their open tables until they end (design §2.9).
7. **The admin stays loopback**: Stas reaches `nat20 ls`, `stop` and the account list over SSH, not over the internet.
8. **Saves** (Stas, 2026-12-29): a story the player left has no time limit and survives a server failure, in the cloud and on a Mac. After a merge that changes the rules it opens at the start of its scene. Old builds are not kept, and before v1.0 a save that a new build cannot read is deleted, with the version said.

## 3. Out

- All-AI tables in the cloud: the host has no token (0105); all-AI runs stay on Stas's Mac on `DirectTransport`.
- Several saves of one story, going back to an earlier moment, and moving a story between a Mac and the cloud: CON-145, in the backlog (saves themselves came in on 2026-12-29).
- Passwords, profiles beyond the Apple id, email and a name, and any use of the account but telemetry.
- Korean, and any language but English and Russian.
- More than one host, autoscaling, a load balancer, regions.
- A second human at one table (Demo scope, out of scope).
- The App Store submission, App Review and the privacy policy page: the store-readiness check owned by Rozalia, after the New Year (Stas, 2026-12-15; `docs/roadmap.md`, "Later"). Row 10 waits on it: the friend installs from the store (Stas, 2026-12-12).
- The Mac app as a cloud client: iPhone first (nat20-app `CLAUDE.md`).
- A landing page and the front door: "Later", no owner here.

## 4. Exit criterion

Each row names its lowest layer (decision 0080). The order of the last three rows is the pair rule: nothing costs the friend an evening before the cheaper rows passed on the same build.

1. Sign-up with a valid Apple identity token makes one account and an account token; a forged, expired or wrong-audience token gets `bad_sign_in`; an account token opens a table with a TLS link in English or Russian; asking again with an open table gives that table back; an unknown or deleted account token (`no_account`) and the host cap (`host_busy`) are refused with their own codes; deleting the account removes it: test, no model (Apple's keys stubbed).
2. Two live tables in parallel in one process, each on recorded model answers made fresh at the same commit (no model), each give the same roll log as a single-table run of the same seed and recording: no shared dice or state. A seat-tape replay starts no engine, so it cannot show this: test, no model.
3. A table with no seat and no relay past the idle limit stops with its story saved and its record (with the account id in `run.json`) stored off the host; a secret-scan refusal writes `held`, is never retried and shows in `nat20 ls`; a manual upload waits on the queue's lock; a relay drop inside the limit still pauses with no end: test, no model.
4. The app's `TableLink` builds `wss://` for a TLS link and `ws://` for a home-network one; a home-network table still works with `NSAllowsLocalNetworking`: Swift test, no model.
5. The host process holds no ChatGPT token: `serve` on the cloud profile refuses `NAT20_CHATGPT_TOKEN_FILE`; no `Bearer`, token, JWT or Apple identity token in run folders or logs; `/admin` is not reachable through the proxy (its own loopback listener) and refuses any request carrying `X-Forwarded-For`: test, no model, plus one check through Caddy on the host in row 8.
6. Hot deploy: with a table open on generation N, deploying N+1 hands port 7020 and the accounts file to N+1 with no account lost and sends new tables to N+1, while the open table's sockets stay connected and its reconnects still reach N; N exits when its last table ends and the reaper removes it; a generation past 24 hours ends its tables with the update line: test, no model (two generations in one test, Caddy's static routing exercised by a matcher test), then seen once on the host in row 8.
7. Vera (fallback) reads the sign-up screen with its recording line, the error lines, the idle-end line and the update-end line, in English, and stops nowhere: a person.
8. Stas, on his own phone away from his home network, signs up and opens a table on the cloud build and plays Mill scene 1, while a merge is deployed under it; the game goes on; audit passes; the run folder is in the runs repo; `/admin` answers nothing through Caddy: a live run smaller than the exit run.
9. All-AI half: an all-AI full *Silent Mill* on `DirectTransport` on Stas's Mac at the same commit as the cloud build, within 120 minutes, every roll cited (rust-table exit row 4 at this commit): a full run (Stas, 2026-12-12: kept).
10. A person who is not Stas and not a developer installs the app from the App Store, signs up, plays Mill scene 1 on the cloud build, leaves in the middle of a later scene and goes on from the same turn another day (no merge that changes the rules is deployed in between), while a second live table runs on the same host (Stas on his phone); the audit passes on both; both run folders are off the host: a person. Played only after rows 1 to 9 and 11 passed on the same build, and after the store release (§3).
11. Saves (added 2026-12-29): a scripted game stopped and opened again at every beat ends with the same rolls and page as one nobody stopped; a lost host costs one beat at most; two tables never write one story; a story whose rules have changed opens at its scene's start; one with another format number is deleted with its line, and no other failure deletes anything: test, no model. Then one story left overnight on Fly opens the next day at its turn, on the same build, inside the times of the saves design §4: a live run smaller than the exit run.

## 5. Scope litmus

Phrases a player would really type or say at the table, and whether play gets better:

| Phrase | Better? |
|---|---|
| "I can play tonight from my sofa, Stas's Mac is off" | Yes: the table no longer needs his Mac or his home network |
| "My sister wants her own game at the same time" | Yes: a second table on the same host, each on its own plan |
| "I locked the phone to make tea, am I still in?" | Yes, since 2026-12-29: a pause, and past the idle limit the story is saved and goes on at the same turn |
| "I am back after a month. Where were we?" | Yes, since 2026-12-29: mostly at the start of the scene, unless a merge broke saves |
| "I search the mill for the missing miller" | No change: the game is the cutover's |
| "Ask the goblin who sent him" | No change |

4 better of 6 with saves; it was 2 of 5 on 2026-12-12, which went to Stas as a question, not a stop (§8 question 7). The milestone buys reach, not play: it is infrastructure, and the litmus is built for game mechanics, so a low score here is expected rather than a warning.

## 6. Cost

Calibration, from GitHub only: the Rust port merged about 40 PRs from 2026-12-06 to 12-12 (table #635 to #706) in three merge batches (12-10 19:15Z, 12-11 17:18Z, 12-12 07:27Z); a stacked PR took 10 to 60 minutes of thread time between openings. The design's price for the port, 0.85 h of Stas's review per PR, was not borne out in calendar; his actual review hours are not in GitHub. The range below uses 0.25 to 0.5 h per code PR and 0.5 to 1 h per docs PR that waits for his `/lgtm`.

| | Price |
|---|---|
| PRs | 10 to 12: this scope with the design and 0128 (one PR, table #718); rows; table 6 to 7 (sign-up and the open-table route with the seat contract, idle limit, TLS link, runs off host, generations and the deploy workflow, Terraform and cloud-init); app 2 to 3 (`wss://`; Sign in with Apple, the sign-up screen and account deletion) |
| PRs waiting on his `/lgtm` | 2: scope with design (table #718) and the deploy workflow (`.github/`) |
| Claude thread-days | 5 to 8 (Claude's estimate) |
| Stas's review | 3 to 6 h |
| Stas at the host | about 1 to 2 h once: `terraform apply` in his AWS account, a domain, the secrets in SSM, the Sign in with Apple service id in his Apple account |
| Stas at the table | row 8, about 0.3 h; row 9 starts unattended on his Mac, a guessed 15 to 25% of a Plus five-hour window (rust-table design §8) |
| The friend | row 10, about 0.75 h, one evening |
| Calendar | 3 to 6 days from the design's merge, after the cutover, at the port's pace |
| Hosting, unverified | one small EC2 instance (2 vCPU, 4 GB), an Elastic IP, a small EBS volume and a domain: tens of USD a month, not priced here; memory per open table is not measured (design §2.6) |
| Saves (added 2026-12-29) | 6 to 8 PRs more, Claude's guess, three of them large (saves design §10); one design for his `/lgtm`; v1.0 ships later by that much, and he took that on the card |
| Model calls | none on the host: each player's own ChatGPT plan |

Cheapest saving: row 8 on Stas's phone before row 10. A failed row 10 costs a friend's evening and Stas's goodwill, which no re-run buys back.

## 7. Questions for the system design

Answered in `docs/design/cloud-deploy-design.md` §2 and §3: sign-up and what an account holds (§2.1); the open-table route and its wire types under Rule 1 (§2.2); the TLS link (§2.3); Caddy (§2.4); the idle limit (§2.5); capacity (§2.6); runs off the host (§2.7); content in the image (§2.8); continuous deployment by generations (§2.9); what a stranger's run folder holds (§2.10); exposure and OpenAI's terms (§2.11); AWS by Terraform (§3).

## 8. Questions for Stas, with his answers (2026-12-12 11:27Z)

1. Who gets in for v1.0? **Friends and family; do not design for traffic, "a good problem to solve later".** And: **a simple sign-up, to track people for telemetry.** Design §2.1 recommends Sign in with Apple.
2. Which host? **"Something I already have, like AWS EC2 or Vercel"; Terraform over Ansible "okayish".** Design §3: EC2 by Terraform and cloud-init; Vercel does not fit a long-lived WebSocket server.
3. Languages? **Russian and English, maybe Korean.** In: English and Russian (Russian on the Rust table comes back through the prompt after CON-56, so this milestone waits on it for row 1's `ru`). Korean: out (§3).
4. How does the friend get the app? **The App Store.** Row 10 waits on the store release, which the store-readiness owner carries.
5. Keep the all-AI half on the Mac? **Yes** (row 9).
6. Strangers' runs to the private runs repo, with a line in the app? **Yes.**
7. The litmus at 2 of 5? **He asked what the litmus is**: see §5; answered in the thread.
8. Idle limit 30 minutes? **Yes.** Since 2026-12-29 the table stops then and the story is saved.
9. Caddy in front? **Yes.**
10. Deploys? **Continuous deployment with hot reload.** Design §2.9: every merge deploys as a new generation; open games stay on the generation that holds them.

Design §5's three follow-ups (Sign in with Apple, no allow-list, generations): all yes, 2026-12-12 17:55Z.

## 9. Rows that would follow

After spec and design merge, in `tasks/cloud-deploy/` (the folder is made by the roadmap thread). Ids are taken from `npm run tasks -- next CON` when written; none is reserved here.

- CON-a: sign-up, accounts and the open-table route in `nat20-seat-contract` and the server, with caps (rows 1, 5).
- CON-b: the idle limit and its stop (row 3).
- CON-c: the TLS link from the server (rows 1, 4).
- CON-d: run folders uploaded off the host when a table ends (row 3).
- CON-e: generations, the deploy workflow and the live-table capacity and isolation test (rows 2, 6, 8).
- CON-i: the host by Terraform and cloud-init (row 8).
- CON-f (nat20-app): `TableLink` over `wss://` (row 4).
- CON-g (nat20-app): Sign in with Apple, the sign-up screen with its recording line, account deletion, the end lines; Vera's read (row 7).
- CON-h: the exit, rows 8 to 10.

## Amendments (proposed; rules silent, followed here)

- A milestone whose exit cannot be an all-AI run on its own build (no token on the host) takes as its AI half an all-AI full run at the same commit on the machine that holds the token. Why: the pair rule (0043, `references/scope.md` step 4) assumes one place runs both halves.
- A milestone that puts a stranger at the table plays Stas's smaller live run first on the same build. Why: the stranger's evening is the dearest input and cannot be re-bought.
