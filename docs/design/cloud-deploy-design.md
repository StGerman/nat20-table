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
Caddy (TLS, certificate renewal)  ── 127.0.0.1:7020 ──►  nat20 serve --cloud   (one process, many tables)
                                                         ├─ per table: loop task + engine OS thread
                                                         ├─ invites.json (0600)
                                                         └─ runs/  ──► nat20-dev runs upload ──► nat20-runs (private)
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

- New route `POST /open` on the public listener, body `OpenTable { invite, adventure }`, answer the existing `TableOpened` (its link names the TLS host). Refusals answer `AdminError` with one code, `no_table`, for an unknown, revoked or capped invite alike: no hint whether an invite exists (scope row 1).
- Types go into `nat20-seat-contract` under Rule 1: `OpenTable` new, `TableOpened` and `AdminError` reused, fixture in `contract/seat/`, a `CHANGELOG.md` line, Swift types regenerated in nat20-app in its second PR.
- The route is rate-limited per address (a fixed window in process, no crate): 10 tries a minute, so guessing a 128-bit code is not the worry; log noise is.
- `/admin` is unchanged and still loopback only: the cloud profile binds the server to `127.0.0.1` behind the proxy, so `/admin` checks `ConnectInfo` exactly as today. The proxy forwards only `/open` and `/table/`.

### 2.3 The link says TLS

- `table_link` gains `&tls=1` when the server runs with `--public-host <name>`; the port is then the proxy's (443). A link without `tls` still means `ws://`, so every home-network link and every saved tape keeps working.
- nat20-app `TableLink` builds `wss://` (and `https://` for `/art/`) when `tls=1`. `NSAllowsLocalNetworking` stays for the home network; no ATS exception is needed for the host, whose certificate is valid.

### 2.4 TLS in front: Caddy

| Option | Pro | Con |
|---|---|---|
| **A. Caddy in front** (recommended) | Certificates and renewal with no code; three-line config; HTTP/2, WebSocket pass-through as is | A second process on the host (Apache-2.0, not linked, so no `deny.toml` entry) |
| B. rustls in `axum` (`axum-server`, `rustls-acme`) | One binary | New dependencies on the gate, renewal code we own, the binary binds 443 as root or with a capability |
| C. The provider's load balancer | Nothing on the host | Ties the design to one provider; costs more than the VM at this size |

A, because nothing in the server changes and nothing new crosses `cargo deny`.

### 2.5 The idle limit

- A table with neither a seat nor a relay connected for **30 minutes** ends as an operator stop: the run folder is written as today and uploaded (§2.7). The number is a flag, `--idle-limit 30m`; home `nat20 serve` keeps no limit, as 0105 says.
- Activity is a connected socket, not traffic: a phone on the seat while a model call waits is not idle. A held relay call counts as connected only while the relay socket is open; a locked phone closes it, so the 30 minutes run from the lock.
- The player sees, on the next open of the app, one line from the table link screen: "This table was put away after half an hour without you. Open a new one with your invitation." The words go to Vera with the invite screen (scope row 7). No save: the game is gone, and the line says so plainly.

### 2.6 Capacity

- Each table costs one engine OS thread, its loop tasks, its histories and its run folder buffers. Not measured. CON-e adds a test with no model that opens N replay tables in one process and records resident memory per table; that number sets the per-host cap.
- Until measured: cap **8 open tables per host** (`--max-tables 8`), the VM 2 vCPU and 4 GB. Each table spends almost all its time waiting on a phone's model call, so CPU is not the expected limit; memory is.
- The model limit is each player's own ChatGPT plan (0105), so tables never compete for model quota.

### 2.7 Runs off the host

- When a table ends (any way), the server runs the upload of that one folder in the background: the same code as `nat20-dev runs upload` (secret scan first), to the private `nat20-runs` with a deploy key that can write only that repository.
- A failed upload keeps the folder on the host's volume and retries on the next table end and at start. A full disk refuses new tables with `no_table`, never ends an open one.
- Langfuse: keys on the host as environment, like the Mac. If Stas prefers no third party for strangers' games, tracing is off with one flag; the run folder already holds what the audit needs.

### 2.8 Content on the host

The deploy image holds the binary and the content of the **same commit**: `scenarios/`, `pregens/`, `game/prompts/` (what CON-56 leaves of it), `worlds/`, `content/registries/`, laid out as a checkout so `--repo` points at it. One build, one commit: `run.json`'s `build.table_commit` names what the player actually played.

### 2.9 The deploy

- A container image built in a GitHub Actions workflow on a push to main after `ci-ok`, pushed to GHCR (the image is public like the repo; no secret is in it).
- The host pulls and restarts by a workflow step over SSH with one secret, the deploy key. Rollback = redeploy the previous image tag.
- **Drain**: the new process waits while the old one has open tables. The old one, told to drain (`nat20 drain` over `/admin`), refuses new tables with `no_table` and exits when its last table ends or the idle limit ends it. A deploy with no open table restarts at once. Two processes never share a port: Caddy switches upstream when the new one is up (two upstream ports, health check on `/open` answering 405 to GET).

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

Scope §8's seven stand. This page adds two:

1. The idle limit: 30 minutes, or another number?
2. Caddy in front (recommended) rather than TLS inside the server?
