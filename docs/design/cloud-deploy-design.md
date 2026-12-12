# Cloud deploy, with several tables in parallel: system design

- **Status:** Proposed, with decision [0128](../decisions/0128-one-cloud-host-opened-by-invite.md). No rows and no code until Stas accepts it.
- **Scope:** `docs/scope/cloud-deploy-scope.md` (Proposed). This page answers its §7 questions, in its order.
- **Builds on:** the Rust table after the cutover (CON-55, CON-56); `docs/design/rust-table-design.md` §5.3 (many games in one process) and §5.4 (`nat20` and `/admin`); decision 0105 (the device carries the model call).

## 1. What changes, in one picture

```
iPhone (Fine Print app, signed in with ChatGPT)
   │  POST https://<host>/open        invite  ──►  TableOpened (link, wss)
   │  wss://<host>/table/{id}/seat     seat token
   │  wss://<host>/table/{id}/relay    relay token  ◄── model calls composed by the table
   ▼
Caddy (TLS, certificate renewal)  ── 127.0.0.1:7020 ──►  nat20 serve --cloud   (one process at a time, many tables)
   forwards /open and /table/ only                        ├─ /admin on its own listener, 127.0.0.1:7021, never proxied
                                                         ├─ per table: loop task + engine OS thread
                                                         ├─ invites.json (0600)
                                                         └─ runs/ (host volume)  ──► upload queue ──► nat20-runs (private)
Stas ── ssh ──► nat20 ls | stop | invite add/revoke   (/admin stays loopback)
```

What does not change: the table, the engine, the seat wire's play messages and the relay wire. The host never holds a ChatGPT token (0105), so it needs no hosted sign-in and no OpenAI partner approval for tokens.

## 2. The answers to scope §7

### 2.1 The invite

- An invite is a fresh token (`token::fresh()`, 32 hex) with a label Stas gives it ("Masha"), a cap on open tables at once (default 1), and a revoked flag. Stored in `~/.nat20/invites.json`, mode 0600, beside `server.json` (`home.rs`), read at start and rewritten on change.
- Stas issues and revokes over SSH: `nat20 invite add <label> [--tables N]` prints the invite as a `fineprint://invite?host=…&code=…` link and its QR code (the same printers as `nat20 qr`); `nat20 invite ls`, `nat20 invite revoke <label>`. These go through `/admin`, so loopback only.
- An invite opens a live table of the adventures the host offers (v1.0: `the_silent_mill`, in the language question 3 picks). It cannot open a replay: a replay names a file on the host.
- The app keeps the invite in the Keychain after the first scan, so a player scans once.

### 2.2 The open-table route

- New route `POST /open` on the public listener, body `OpenTable { invite, adventure }`, answer the existing `TableOpened` (its link names the TLS host).
- Two refusal codes, so the app never blames the player for a busy host:
  - `no_table`: an unknown, revoked or capped invite, alike: no hint whether an invite exists (scope row 1). The app says the invitation did not open a table and to ask the person who sent it.
  - `host_busy`: the host's table cap, a drain (§2.9) or a full disk. The app says the table is busy and to try again in a while.
- Wire types under Rule 1, all in `nat20-seat-contract`, one fixture each in `contract/seat/` and one `CHANGELOG.md` line:
  - new: `OpenTable`; `InviteNew { label, tables }`, `InviteIssued { label, link }`, `InviteList`, `InviteRevoked`; `Drain` and its answer `Draining { open_tables }`;
  - `AdminErrorCode` gains `no_table` and `host_busy`;
  - `TableList` gains an optional `held`, the run folders a secret scan refused (§2.7);
  - `ServerFile` (`~/.nat20/server.json`) gains an optional `admin_port`; the CLI sends `/admin` there when it is set, else to `port` as today;
  - `TableOpened` and `AdminError` are reused.
  These are additions only, so `WIRE_VERSION` stays 1 (Rule 2); the app's Swift types are regenerated in its invite PR, and an older app that meets an unknown code shows its generic "the table did not open" line rather than failing to decode (the app PR adds that fallback and its test).
- Rate limit, per player address: Caddy's `reverse_proxy` replaces any incoming `X-Forwarded-For` with the address it saw (its default when `trusted_proxies` is unset), and the server, started with `--behind-proxy`, reads that header only on connections from loopback. 10 tries a minute per address, a fixed window in process, no crate. Guessing a 128-bit code is not the worry; log noise is.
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
- The player sees, on the next open of the app, one line from the table link screen: "This table was put away after half an hour without you. Open a new one with your invitation." The words go to Vera with the invite screen (scope row 7). No save: the game is gone, and the line says so plainly.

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

The deploy image holds the binary and the content of the **same commit**: `scenarios/`, `pregens/`, `game/prompts/` (what CON-56 leaves of it), `worlds/`, `content/registries/`, laid out as a checkout so `--repo` points at it. What must outlive an image is not in it: `runs/` (a new `--runs-dir`) and `~/.nat20` (`NAT20_HOME`: `server.json`, `invites.json`, and the runs clone with its lock, which the container names by `NAT20_RUNS_CLONE` since the uploader does not follow `NAT20_HOME`) are host volumes mounted into the container.
- The container runs with host networking (`--network host`), so Caddy and Stas's SSH commands reach `127.0.0.1:7020` and `:7021` as true loopback and the server's loopback checks mean what they say. Stas's commands run as `docker exec nat20 nat20 …`; the host has no binary of its own. One build, one commit: `run.json`'s `build.table_commit` names what the player actually played.

### 2.9 The deploy

- A container image built in a GitHub Actions workflow on a push to main after `ci-ok`, pushed to GHCR (the image is public like the repo; no secret is in it). Built on every merge, deployed nightly or by hand.
- On the host, a systemd unit runs the image named in `/srv/nat20/current-tag` and restarts it whenever it exits. A deploy, over SSH with one secret, writes the new tag and sends `nat20 drain`; it does not wait. When the new tag equals the current one, it does nothing: no drain for no change. Rollback = write the previous tag and drain again.
- **Drain, one process at a time**: a draining server refuses new tables with `host_busy` and exits when its last table ends or the idle limit ends it, or at a hard deadline of **3 hours** after the drain, when any table still open ends as an operator stop with its run folder written and queued. Its player sees a line of its own, not the idle one: "The table had to close for an update. This game ends here; open a new one with your invitation." It goes to Vera with the other lines. systemd then starts the new tag. A deploy with no open table restarts at once. Two servers never run together, so `server.json`, `invites.json` and the runs clone always have one owner, and Caddy is never reloaded under an open WebSocket.
- The cost is that nobody can open a new table while a drain waits, up to the 3-hour deadline. Deploys therefore run at a quiet hour: nightly on a schedule or by hand, never on every push.

### 2.10 What a stranger's run folder holds

The same as ours: the player's typed lines, every model request with the Narrator's prompts and hidden scene data, the engine log. 0105 already sends those prompts through the player's device. The runs repo is private (checked 2026-12-12). The app tells the player before the first table, in one line on the invite screen, that the game is recorded to improve it (scope §8 question 6 is Stas's).

### 2.11 Exposure and OpenAI's terms

The host is the first time the table is reachable from the internet; decision 0128 records it. 0105's unchecked question, OpenAI's terms for calls a server composes and a player's device sends, now applies to strangers, not only Stas. It stays with the store-readiness check his PR and marketing colleague or he owns (roadmap, Later); the design does not wait on it, but the exit's row 10 should not be played before someone has read the terms.

## 3. Host provider

The design needs one small Linux VM with a public IPv4 address, a disk that survives restarts, SSH and Docker. Any provider does. Two candidates, prices not verified here (scope §6 says 5 to 40 USD a month):

- **Hetzner Cloud** (a small Arm or x86 VM): cheapest; Stas pays by card, EU data centres.
- **Fly.io** (one Machine and a volume): no VM to patch, but its proxy and machine restarts make the drain and the single-process rule harder to hold; the design would need `min/max = 1` and a volume pinned to one Machine.

Recommendation: a plain VM (Hetzner or equal), because the design is "one process that must not be restarted under an open table", which a VM keeps simple. Stas picks (scope §8 question 2).

## 4. Rows this implies

As scope §9 lists (CON-a to CON-h); written after Stas accepts this page. Order: CON-a and CON-c first (they carry the contract), then CON-b, CON-d, CON-e; the app's two in parallel after CON-a merges; the exit last.

## 5. Questions for Stas

Scope §8's seven stand. This page adds three:

1. The idle limit: 30 minutes, or another number?
2. Caddy in front (recommended) rather than TLS inside the server?
3. Deploys nightly or by hand, with new tables refused while a drain waits (recommended), rather than on every merge?
