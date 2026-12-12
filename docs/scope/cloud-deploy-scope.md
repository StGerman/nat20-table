# Cloud deploy, with several tables in parallel: scope

Status: Proposed. Drafted 2026-12-12 on main 5cecc6a by Yan at Stas's ask (2026-12-12 08:21Z, in the dependency-map thread: «Ok for all recommendation»). No number (decision 0085). No rows until this scope and the system design are both merged.
Inputs: `docs/roadmap.md` ("Order now", v1.0 needs; "Later": cloud deploy, no doc, no folder); the OKR draft's objectives Play (a stranger can play it) and Scale; `docs/design/rust-table-design.md` §5.3 and §5.4; decision 0105. The system design is `docs/design/cloud-deploy-design.md` with decision 0128, both Proposed, in the same PR as this scope (one concern: the milestone's design pass); §7 lists what it must answer.
Order: after the cutover. CON-55 (table #713, open) and CON-56 gate every change to table code; this milestone builds on the Rust table only.

## 1. Goal

A friend with only the Fine Print app and an invite opens their own table and plays from anywhere, on a server that is always on and holds several tables at once, with no Mac of Stas's in the room.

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

1. **One cloud host** running `nat20 serve` from a build of main, always on, with the content of the same commit beside it. One process, many tables. No ChatGPT token on the host.
2. **TLS**: the app reaches the host over `wss://` on a name with a valid certificate. The link says when a table is TLS; the app builds `wss://` for it and keeps `ws://` for a home-network table. App change and table change.
3. **A table opened by invite, from the app**: the player enters an invite once; the app asks the host for a new table and sits down at it. No accounts, no sign-in on the server. Invites are issued by Stas from his machine. A cap on open tables per invite and per host.
4. **Idle limit**: a table with no seat and no relay for longer than the limit ends as an operator stop, and its run folder is written as today. A locked phone inside the limit is still a pause (0105).
5. **Runs kept off the host**: every ended table's run folder goes to the private runs repo, with the upload's secret scan; nothing a run needs stays only on the host.
6. **Deploy from main by CI**: a merge to main builds; deploys run nightly or by hand and drain first; a deploy never ends an open table before the idle limit or the drain's deadline would have.
7. **The admin stays loopback**: Stas reaches `nat20 ls`, `stop` and the invite list over SSH, not over the internet.

## 3. Out

- All-AI tables in the cloud: the host has no token (0105); all-AI runs stay on Stas's Mac on `DirectTransport`.
- Save and resume of a game: Demo scope, out of scope; a restart past the idle limit ends a table as today.
- Accounts, sign-in or a user list on the server.
- More than one host, autoscaling, a load balancer, regions.
- A second human at one table (Demo scope, out of scope).
- The App Store, App Review and how a stranger installs the app: the store-readiness check is owned by Stas or his PR and marketing colleague (`docs/roadmap.md`, "Later"). This scope assumes the friend already has the app (§8 question 4).
- The Mac app as a cloud client: iPhone first (nat20-app `CLAUDE.md`).
- A landing page and the front door: "Later", no owner here.

## 4. Exit criterion

Each row names its lowest layer (decision 0080). The order of the last three rows is the pair rule: nothing costs the friend an evening before the cheaper rows passed on the same build.

1. An invite opens a table and gets a TLS link; an unknown, revoked or capped invite gets no table and no hint whether it exists; the per-invite and per-host caps refuse the next table: test, no model.
2. Two live tables in parallel in one process, each on recorded model answers made fresh at the same commit (no model), each give the same roll log as a single-table run of the same seed and recording: no shared dice or state. A seat-tape replay starts no engine, so it cannot show this: test, no model.
3. A table with no seat and no relay past the idle limit ends, writes its run folder and uploads it; a secret-scan refusal writes `held`, is never retried and shows in `nat20 ls`; a manual upload waits on the queue's lock; a relay drop inside the limit still pauses with no end: test, no model.
4. The app's `TableLink` builds `wss://` for a TLS link and `ws://` for a home-network one; a home-network table still works with `NSAllowsLocalNetworking`: Swift test, no model.
5. The host process holds no ChatGPT token: `serve` on the cloud profile refuses `NAT20_CHATGPT_TOKEN_FILE`; no `Bearer`, token or JWT in run folders or logs; `/admin` is not reachable through the proxy (its own loopback listener) and refuses any request carrying `X-Forwarded-For`: test, no model, plus one check through Caddy on the host in row 8.
6. A deploy while a table is open does not end it before the idle limit or the drain's 3-hour deadline; at the deadline the table ends as an operator stop with its run folder written and the update line shown; a deploy with no table open, or with no new image, restarts at once or not at all: test, no model (the drain logic), then seen once on the host in row 8.
7. Vera (fallback) reads the invite screen, its error lines, the idle-end line and the update-end line, and stops nowhere: a person.
8. Stas, on his own phone away from his home network, opens a table with an invite on the cloud build and plays Mill scene 1; audit passes; the run folder is in the runs repo; `/admin` answers nothing through Caddy: a live run smaller than the exit run.
9. All-AI half: an all-AI full *Silent Mill* on `DirectTransport` on Stas's Mac at the same commit as the cloud build, within 120 minutes, every roll cited (rust-table exit row 4 at this commit): a full run. Played only if Stas keeps the pair rule here (§8 question 5).
10. A person who is not Stas and not a developer, given only the app and an invite, opens a table and plays Mill scenes 1 and 3 on the cloud build, while a second live table runs on the same host (Stas on his phone); the audit passes on both; both run folders are off the host: a person. Played only after rows 1 to 8 (and 9 if kept) passed on the same build.

## 5. Scope litmus

Phrases a player would really type or say at the table, and whether play gets better:

| Phrase | Better? |
|---|---|
| "I can play tonight from my sofa, Stas's Mac is off" | Yes: the table no longer needs his Mac or his home network |
| "My sister wants her own game at the same time" | Yes: a second table on the same host, each on its own plan |
| "I locked the phone to make tea, am I still in?" | Same: a pause as today, up to the idle limit; past it, the table ends (worse than today, no save) |
| "I search the mill for the missing miller" | No change: the game is the cutover's |
| "Ask the goblin who sent him" | No change |

2 better of 5. Fewer than 3 goes to Stas as a question, not a stop (§8 question 7). The milestone buys reach, not play.

## 6. Cost

Calibration, from GitHub only: the Rust port merged about 40 PRs from 2026-12-06 to 12-12 (table #635 to #706) in three merge batches (12-10 19:15Z, 12-11 17:18Z, 12-12 07:27Z); a stacked PR took 10 to 60 minutes of thread time between openings. The design's price for the port, 0.85 h of Stas's review per PR, was not borne out in calendar; his actual review hours are not in GitHub. The range below uses 0.25 to 0.5 h per code PR and 0.5 to 1 h per docs PR that waits for his `/lgtm`.

| | Price |
|---|---|
| PRs | 8 to 9: this scope with the design and 0128 (one PR, table #718); rows; table 4 to 5 (invite route and caps with the seat contract, idle limit, TLS link, runs off host, deploy workflow with drain); app 2 (`wss://`, the invite screen) |
| PRs waiting on his `/lgtm` | 2 or 3: scope with design (table #718), the deploy workflow (`.github/`), and rows only if they ride a held path (`tasks/` is not one) |
| Claude thread-days | 5 to 8 (Claude's estimate) |
| Stas's review | 3 to 6 h |
| Stas at the host | about 1 to 2 h once: the provider account, a domain, DNS, the deploy secret; his money and his name on the account |
| Stas at the table | row 8, about 0.3 h; row 9 starts unattended on his Mac, a guessed 15 to 25% of a Plus five-hour window (rust-table design §8) |
| The friend | row 10, about 0.75 h, one evening |
| Calendar | 3 to 6 days from the design's merge, after the cutover, at the port's pace |
| Hosting, unverified | 5 to 40 USD a month for one small VM (2 vCPU, 4 GB) depending on provider, plus a domain at 10 to 20 USD a year; memory per open table is not measured (§7 question 6) |
| Model calls | none on the host: each player's own ChatGPT plan |

Cheapest saving: row 8 on Stas's phone before row 10. A failed row 10 costs a friend's evening and Stas's goodwill, which no re-run buys back.

## 7. Questions for the system design

`docs/design/cloud-deploy-design.md` must answer:

1. The invite: its format, where invites live on the host, how Stas issues and revokes one (an `/admin` route, so loopback), and what an invite is allowed to open (adventure, language, how many tables).
2. The open-table route the app calls: a seat contract addition in `nat20-seat-contract` under Rule 1 (messages, errors, fixture, `WIRE_VERSION`), and whether it reuses `/admin`'s `NewTable` and `TableOpened` shapes.
3. The link: how it says TLS (a new parameter or a new scheme value), whether a link without it still means `ws://`, and the port; the matching change in nat20-app `TableLink`.
4. TLS termination: in process (rustls in `axum`) or a proxy in front; who renews the certificate. Licences of whatever is added (Rule 7, `deny.toml`).
5. The idle limit's number, what counts as activity (seat, relay, an outstanding model call), and the line the player sees when it ends.
6. Capacity: memory and threads per open table (each engine has its own OS thread), the per-host cap that follows, and the VM size it implies.
7. Runs off the host: the runs repo through `nat20-dev runs upload` (a deploy key on the host with write to the private runs repo only) or object storage; when the upload runs; what happens when it fails. Langfuse keys on the host or tracing off.
8. Content on the host: a checkout of the same commit or files baked into the image, so the build and the content cannot drift.
9. The deploy: where the build runs, the workflow's secrets, the drain, and a rollback.
10. What a stranger's run folder holds (their typed lines, the Narrator's prompts with hidden scene data, as 0105 already accepts for the phone) and where it may go.
11. Whether the cloud host is the decision record for "the server is reachable from the internet", and what 0105's still-unchecked OpenAI terms (server-composed calls on a player's token) mean for a host strangers use.

## 8. Questions for Stas

1. Who gets invites for v1.0, and how many: friends and family by name, a fixed count, one table per invite at a time or several?
2. Which host provider, and whose account and card pay for it and the domain: yours, or shared with his PR and marketing colleague?
3. English only for v1.0 in the cloud, or Russian as well (today a live game on the Rust table plays in English; `nat20 new --lang` is for replays only, `crates/nat20-cli/src/main.rs` lines 58 to 61)?
4. How does the friend of row 10 get the app before the store: TestFlight on your Apple account, or wait for the store-readiness check his PR and marketing colleague owns?
5. The pair rule: keep row 9 (an all-AI full Mill on your Mac at the cloud build's commit, unattended), or let row 8 stand for the AI half here, since the host carries no all-AI table and the game is the cutover's? I recommend keeping it: it costs no time at the table.
6. Strangers' run folders: may they go to the private runs repo as ours do, and does the app tell the player before they play?
7. The litmus is 2 better of 5: the milestone buys reach, not play. Go on as scoped?

## 9. Rows that would follow

After spec and design merge, in `tasks/cloud-deploy/` (the folder is made by the roadmap thread). Ids are taken from `npm run tasks -- next CON` when written; none is reserved here.

- CON-a: the invite and the open-table route in `nat20-seat-contract` and the server, with caps (rows 1, 5).
- CON-b: the idle limit and its stop (row 3).
- CON-c: the TLS link from the server (rows 1, 4).
- CON-d: run folders uploaded off the host when a table ends (row 3).
- CON-e: the host, the deploy workflow, the drain and the live-table capacity and isolation test (rows 2, 6, 8).
- CON-f (nat20-app): `TableLink` over `wss://` (row 4).
- CON-g (nat20-app): the invite screen and its lines, Vera's read (row 7).
- CON-h: the exit, rows 8 to 10.

## Amendments (proposed; rules silent, followed here)

- A milestone whose exit cannot be an all-AI run on its own build (no token on the host) takes as its AI half an all-AI full run at the same commit on the machine that holds the token. Why: the pair rule (0043, `references/scope.md` step 4) assumes one place runs both halves.
- A milestone that puts a stranger at the table plays Stas's smaller live run first on the same build. Why: the stranger's evening is the dearest input and cannot be re-bought.
