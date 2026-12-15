# Cloud deploy, with several tables in parallel: system design

- **Superseded in part (2026-12-14):** §2.7, §2.9 and §3 by `cloud-host-fly-design.md` (decision 0141); sign-up by decision 0139; the model call by decision 0140.
- **Status:** Accepted by Stas, 2026-12-12 (his `/lgtm` on table #718), with decision [0128](../decisions/0128-one-cloud-host-with-sign-up.md). Rows: `tasks/cloud-deploy/`, CON-73 to CON-82.
- **Scope:** `docs/scope/cloud-deploy-scope.md` (Accepted). This page answers its §7 questions, in its order.
- **Builds on:** the Rust table after the cutover (CON-55, CON-56); `docs/design/rust-table-design.md` §5.3 (many games in one process) and §5.4 (`nat20` and `/admin`); decision 0105 (the device carries the model call).

## 0. Stas's answers of 2026-12-12 (11:27Z), folded in

Friends and family get in; traffic is not designed for ("a good problem to solve later"). A simple **sign-up** replaces invites, to know who plays for telemetry. **AWS EC2**, set up by **Terraform**. **English and Russian** at the exit, Korean maybe later. The friend gets the app from the **App Store**, not TestFlight. The all-AI half stays on his Mac. Strangers' runs go to the private runs repo, with a line telling them. **30 minutes** idle. **Caddy**. **Continuous deployment with hot reload**: every merge reaches the host, and no open game is ended by it (§2.9).

## 1. What changes, in one picture

```
iPhone (Fine Print app: Sign in with Apple for the table, ChatGPT for the model)
   │  POST https://<host>/signup      Apple identity token  ──►  account token (Keychain)
   │  POST https://<host>/open        account token          ──►  TableOpened (link, wss)
   │  wss://<host>/table/{id}/seat     seat token
   │  wss://<host>/table/{id}/relay    relay token  ◄── model calls composed by the table
   ▼
Caddy (TLS, one static config, never reloaded on deploy)
   ├─ /signup, /open, /account ──► 127.0.0.1:7020, held by the newest generation
   └─ /table/g{P}-t{k}/…        ──► 127.0.0.1:{P}, the generation that holds the table (P in 7100-7199)
                                    each generation: /admin on its own loopback port (7200 + n), never proxied
                                                     per table: loop task + engine OS thread
accounts.json (owned by the newest generation) · runs/ (host volume) ──► upload queue ──► nat20-runs (private)
Stas ── ssh ──► nat20 ls | stop | accounts
```

What does not change: the table, the engine, the seat wire's play messages and the relay wire. The host never holds a ChatGPT token (0105), so it needs no ChatGPT sign-in and no OpenAI partner approval for tokens.

## 2. The answers to scope §7

### 2.1 Sign-up

| Option | Pro | Con |
|---|---|---|
| **A. Sign in with Apple** (recommended) | One tap on an iPhone; no password on our side; Apple gives a stable user id and an email (often a private relay address); satisfies App Store guideline 4.8 by itself | iPhone and Mac only, which is the app's reach anyway |
| B. Email with a one-time code | Works anywhere | We send mail (a provider, deliverability, a bounce path), and a code screen Vera may stumble on |
| C. Invite codes, no account (the first draft) | No personal data | Does not tell us who plays, which is what Stas wants |

- The app signs in with Apple once, with a nonce whose SHA-256 it puts in the Apple request, and posts Apple's identity token and the nonce to `POST /signup`. The server checks it against Apple's public keys (audience = one of the app's bundle ids, iPhone and Mac, listed in the server's config; issuer Apple; not expired; the token's nonce equal to the hash of the one sent, so a captured token cannot be replayed without it; one new crate, `jsonwebtoken`, MIT, under `cargo deny`), creates or finds the account by Apple's `sub`, and answers an **account token** (`token::fresh()`), which the app keeps in the Keychain. Later calls carry only the account token.
- An account is `{ id, apple_sub, email, display_name, created, last_seen, tables_opened }` in `~/.nat20/accounts.json`, mode 0600. No password, no ChatGPT detail, no plan name (0105).
- **Telemetry** is the account id, written into each run's `run.json` (new optional `account`) and sent to Langfuse as the trace's user id; `last_seen` and `tables_opened` on the account. Nothing else is collected. `nat20 accounts` over SSH lists them for Stas.
- **Deleting the account** is in the app's Settings (App Store guideline 5.1.1(v) requires it for any app that creates accounts): `DELETE /account` (with the account token) removes the record and its token; run folders keep only the opaque id. Caddy forwards `/account` with `/signup` and `/open`.
- Who may sign up: anyone who has the app. The cap is per host, not per person: no allow-list, as Stas said traffic is a later problem. One open table per account at a time keeps one person from filling the host by accident; asking again gives back that table (§2.2), so a reinstalled app or a second device rejoins it.
- A privacy policy page is required for the store listing; it is the store-readiness owner's, not this milestone's, and the design's data list above is its input.

### 2.2 The open-table route

- `POST /open` with `Authorization: Bearer <account token>`, body `OpenTable { adventure, language }`, answer the existing `TableOpened` (its link names the TLS host). `language` is `en` or `ru` at the exit (scope §2). The app picks it from the phone's preferred languages (Russian if Russian comes first, else English) and the player can switch it in Settings (Stas, 2026-12-12 17:58Z, on this PR); the choice holds for the next table, never the one in play. Korean is a prompt language the table does not have yet.
- An account that already has an open table gets **that table** back (the same `TableOpened`, its link and tokens; the account token already proves who asks), so a reinstalled app or a second device rejoins instead of being shut out.
- Two refusal codes, so the app never blames the player for a busy host:
  - `no_account`: an unknown or deleted account token. The app signs in with Apple again, without a word to the player unless that fails.
  - `host_busy`: the host's table cap or a full disk. The app says the table is busy and to try again in a while.
- Wire types under Rule 1, all in `nat20-seat-contract`, one fixture each in `contract/seat/` and one `CHANGELOG.md` line:
  - new: `SignUp { apple_identity_token, nonce, display_name }` and `SignedUp { account_token }`; `OpenTable`; `AccountDeleted` for `DELETE /account`; `AccountList` for `/admin`; `Drain` and its answer `Draining { open_tables }` for `/admin`;
  - `AdminErrorCode` gains `no_account`, `host_busy` and `bad_sign_in`;
  - `TableList` gains an optional `held`, the run folders a secret scan refused (§2.7), and each `TableInfo` an optional `generation`;
  - `ServerFile` gains optional `admin_port` and `generation`; each generation writes `server-<gen>.json` and the CLI talks to the newest unless given `--gen`;
  - `TableOpened` and `AdminError` are reused.
  These are additions only, so `WIRE_VERSION` stays 1 (Rule 2); the app's Swift types are regenerated in its sign-up PR, and an older app that meets an unknown code shows its generic "the table did not open" line rather than failing to decode (the app PR adds that fallback and its test).
- Rate limit, per player address: Caddy's `reverse_proxy` replaces any incoming `X-Forwarded-For` with the address it saw (its default when `trusted_proxies` is unset), and the server, started with `--behind-proxy`, reads that header only on connections from loopback. 10 tries a minute per address on `/signup`, `/open` and `/account`, a fixed window in process, no crate.
- `/admin` behind a proxy: every proxied request arrives from loopback, so today's loopback check alone would let the internet through a careless Caddy config. The cloud profile therefore serves `/admin` on its **own listener** (`--admin-port`, bound to `127.0.0.1`, never named in the Caddy config), and the public listener has no `/admin` routes at all. It also refuses any `/admin` request that carries `X-Forwarded-For`. Scope row 5 tests `/admin` through Caddy as well as directly.

### 2.3 The link says TLS

- `table_link` gains `&tls=1` when the server runs with `--public-host <name>`; the port is then the proxy's (443). A link without `tls` still means `ws://`, so every home-network link and every saved tape keeps working.
- nat20-app `TableLink` builds `wss://` (and `https://` for `/art/`) when `tls=1`. `NSAllowsLocalNetworking` stays for the home network; no ATS exception is needed for the host, whose certificate is valid.

### 2.4 TLS in front: Caddy

| Option | Pro | Con |
|---|---|---|
| **A. Caddy in front** (recommended) | Certificates and renewal with no code; three-line config; HTTP/2, WebSocket pass-through as is | A second process on the host (Apache-2.0, not linked, so no `deny.toml` entry) |
| B. rustls in `axum` (`axum-server`, `rustls-acme`) | One binary | New dependencies on the gate, renewal code we own, the binary binds 443 as root or with a capability |
| C. The provider's load balancer | Nothing on the host | Ties the design to one provider; costs more than the VM at this size |

A, because the server gets no TLS code and no new crate crosses `cargo deny`. The proxy costs A two server changes that B would not need (§2.2: `--behind-proxy` and the admin listener); both are small and add no crate.

### 2.5 The idle limit

- A table with neither a seat nor a relay connected for **30 continuous minutes** ends as an operator stop: the run folder is written as today and uploaded (§2.7). The number is a flag, `--idle-limit 30m`; home `nat20 serve` keeps no limit, as 0105 says.
- Activity is a connected socket, not traffic: a phone on the seat while a model call waits is not idle. A locked phone closes both sockets, so the 30 minutes run from the lock. Any reconnect, seat or relay, resets the clock to zero; a flaky link that reconnects every few minutes never idles out, which is right: someone is there.
- A model call in flight when the relay closed is held, as 0105 says, and resent with the same id and body when a relay is back; if the idle limit ends the table first, the call is cancelled with the table and the run folder records it as aborted, as an operator stop does today.
- The player sees, on the next open of the app, one line from the table link screen: "This table was put away after half an hour without you. Open a new one." The words go to Vera with the sign-up screen (scope row 7). No save: the game is gone, and the line says so plainly.

### 2.6 Capacity

- Each table costs one engine OS thread, its loop tasks, its histories and its run folder buffers. Not measured. A seat-tape replay (`nat20 new --replay`) starts no engine and no agents, so it cannot measure this. CON-e adds a test with no model that runs N **live** tables in one process on recorded model answers (`ReplayTransport`, `responses/record.rs`) made fresh at the same commit by the CON-54 harness's stand-in model, as Stas decided for CI on 2026-12-11 (the CON-46 baseline no longer replays on today's prompts). The test records resident memory per table at the end of scene 1; that number sets the per-host cap. The same test checks isolation: each table's roll log matches a single-table run of the same seed and recording.
- Until measured: cap **8 open tables per host** (`--max-tables 8`), the VM 2 vCPU and 4 GB. Each table spends almost all its time waiting on a phone's model call, so CPU is not the expected limit; memory is.
- The model limit is each player's own ChatGPT plan (0105), so tables never compete for model quota.

### 2.7 Runs off the host

- When a table ends (any way), its folder joins an **upload queue**: one task in the server that uploads one folder at a time with the same code as `nat20-dev runs upload` (secret scan first), to the private `nat20-runs` with a deploy key that can write only that repository. One task means two tables ending together never touch the runs clone at once; the queue also takes a new lock, an `flock` on `runs-repo.lock` beside the clone, which CON-d adds to `nat20-dev runs upload` too, so a manual upload over SSH waits instead of colliding (today's uploader takes no lock).
- The queue is the folders under `runs/` with neither an `uploaded` nor a `held` marker, so it survives a restart. A failed upload is retried on a timer (15 minutes, doubling to 4 hours), independent of table activity. A secret-scan refusal writes `held` and is never retried: `nat20 ls` lists held folders for Stas.
- A full disk refuses new tables with `host_busy`, never ends an open one.
- Langfuse: keys on the host as environment, like the Mac. If Stas prefers no third party for strangers' games, tracing is off with one flag; the run folder already holds what the audit needs.

### 2.8 Content on the host

The deploy image holds the binary and the content of the **same commit**: `scenarios/`, `pregens/`, `game/prompts/` (what CON-56 leaves of it), `worlds/`, `content/registries/`, laid out as a checkout so `--repo` points at it. What must outlive an image is not in it: `runs/` (a new `--runs-dir`) and `~/.nat20` (`NAT20_HOME`: the `server-<gen>.json` files, `accounts.json`, and the runs clone with its lock, which the container names by `NAT20_RUNS_CLONE` since the uploader does not follow `NAT20_HOME`) are host volumes mounted into each container.
- Containers run with host networking (`--network host`), so Caddy and Stas's SSH commands reach each generation's ports on `127.0.0.1` as true loopback and the server's loopback checks mean what they say. Stas's commands run as `docker exec nat20-g<N> nat20 …`; the host has no binary of its own. One build, one commit: `run.json`'s `build.table_commit` names what the player actually played.

### 2.9 Continuous deployment with hot reload

Stas wants every merge on the host, with no open game ended by it. A running Rust process cannot swap its code under a live game: the loop, the agents' histories and the engine session are in its memory, and there is no save to move them (Demo scope). So "hot" is done by **generations**: the new build takes every new table at once, and the old build keeps its own tables until they end.

- **Build.** A GitHub Actions workflow on every push to main after `ci-ok` builds the image and pushes it to GHCR (public like the repo; no secret in it), tagged by commit.
- **Caddy never changes on a deploy.** Any change to Caddy's config, through its admin API too, loads a new config and closes proxied WebSockets. So its config is static: `/signup`, `/open`, `/account` go to `127.0.0.1:7020`; `/table/g{P}-…` goes to `127.0.0.1:{P}`, where the path matcher accepts only `P` in 7100 to 7199, so no path can reach an admin port or anything else on the host. Caddy retries a refused connection on 7020 for a few seconds (`lb_try_duration`), which covers the handover below.
- **A generation is its port.** `nat20 serve --generation <P>` listens for tables on `127.0.0.1:P` and for `/admin` on `127.0.0.1:(P + 100)`, and mints table ids `g<P>-t<k>` instead of today's `t<k>` (`server.rs` mints and parses `t<n>` in `number()`; CON-e changes both, with their test). A table's link and every reconnect (a phone that locked, a dropped relay) reach the process that holds it. Nothing else changes in the link.
- **Start the new generation.** The workflow reaches the host over SSH (one secret) and runs `deploy.sh <tag>`: start a container from the new tag with the next free `P`, wait for its health route on its own port, then send `nat20 drain` to the generation holding 7020.
- **Hand over 7020 and the accounts.** On `drain`, the old generation closes its 7020 listener, stops writing `accounts.json` (it has flushed every write already: each write is a write to a temporary file and a rename), and answers `Draining`. The new generation, which has been trying to bind 7020 every 200 ms, binds it and only then loads `accounts.json`. At no moment do two processes write the file, and `/open` is refused for well under a second, which Caddy's retry hides.
- **Old generations drain by themselves.** A draining generation exits when its last table ends, by the game's end, a stop or the 30-minute idle limit. Several may be draining after a busy day; each costs only its open tables. Its `server-<P>.json` is its own; the runs clone is shared, serialised by the `flock` of §2.7.
- **Supervision.** Every generation runs with Docker's `--restart unless-stopped`, and the newest one's `P` is written to `/srv/nat20/current`. A reaper (a systemd timer, every minute) asks each other generation over its `/admin` for its open tables and removes its container at zero. After a crash the newest comes back on its own port and takes 7020 again; after a host reboot every generation comes back empty, the reaper removes all but the one in `current`, and Caddy, whose config is a file, needs nothing.
- **Content-only changes** (a scene's text, a prompt) take the same path: every new table reads the content of its own generation's commit, so a writer's merge is live for the next table within minutes, and a table in play never sees its scene change under it.
- **Rollback** = deploy the previous tag as a new generation; the bad one drains like any other.
- **Hard limits.** A generation older than 24 hours with tables still open ends them as operator stops, with their run folders written and queued, and their players see: "The table had to close for an update. This game ends here; open a new one." That line goes to Vera with the others. At a 2-hour Mill it should never fire.
- Not chosen: true in-process hot reload (a dynamic library or a scripting layer for the loop). It would need the game's whole state to survive a code swap, which is a save system by another name, and saving is out of scope.

### 2.10 What a stranger's run folder holds

The same as ours: the player's typed lines, every model request with the Narrator's prompts and hidden scene data, the engine log. 0105 already sends those prompts through the player's device. The runs repo is private (checked 2026-12-12). The app tells the player before the first table, in one line on the sign-up screen, that the game is recorded with their account id to improve it (Stas, 2026-12-12: yes).

### 2.11 Exposure and OpenAI's terms

The host is the first time the table is reachable from the internet; decision 0128 records it. 0105's unchecked question, OpenAI's terms for calls a server composes and a player's device sends, now applies to strangers, not only Stas. It stays with the store-readiness check his PR and marketing colleague or he owns (roadmap, Later); the design does not wait on it, but the exit's row 10 should not be played before someone has read the terms.

## 3. Host: AWS EC2 by Terraform

Stas prefers what he already has: AWS or Vercel. Vercel runs functions and edge code, not a process that holds WebSockets and engine threads for two hours, so it does not fit the table. EC2 does.

- **Terraform** (in `deploy/terraform/` in this repo) creates: one EC2 instance (Arm, 2 vCPU, 4 GB, for example `t4g.medium`; price not verified here), an Elastic IP, a security group open on 443 and 80 (Caddy's certificate challenge) to the world and 22 to Stas's addresses only, an EBS volume for `runs/` and `~/.nat20`, and a DNS record for the host name.
- **Setup on first boot by cloud-init**, not Ansible: install Docker and Caddy, mount the volume, write `deploy.sh` and the Caddy base config. One file, in the same Terraform folder; Ansible adds a second tool for one machine.
- **Secrets** (the runs deploy key, Langfuse keys) go into AWS SSM Parameter Store by hand once and are read by cloud-init; none is in Terraform state or the repo. The GitHub workflow holds only the SSH key it deploys with.
- Terraform state in an S3 bucket in Stas's account, or local on his Mac to start; his choice at setup.

## 4. Rows this implies

As scope §9 lists (CON-a to CON-i); written after Stas accepts this page. Order: CON-a and CON-c first (they carry the contract), then CON-b, CON-d, CON-e and CON-i (the host) side by side; the app's two in parallel after CON-a merges; the exit, CON-h, last.

## 5. Stas's answers (2026-12-12 17:55Z)

1. Sign-up by Sign in with Apple: **yes**.
2. Anyone with the app may sign up, with only a host cap: **yes**.
3. Hot deploys by generations: **"Yes, totally okay."**

No questions remain open on this page.
