# Cloud host: one Fly Machine per game, players' records in S3

- **Status:** Accepted by Stas (thread "Choose cloud deploy hosting design", 2026-12-14 22:30Z: "host Fly; players' games: AWS S3"), with decision [0141](../decisions/0141-fly-machine-per-game.md). Replaces `cloud-deploy-design.md` §2.7 (runs off the host), §2.9 (generations) and §3 (EC2 by Terraform); the rest of that page stands, read with decisions 0139 (ChatGPT sign-in) and 0140 (agents on the device).
- **Inputs:** Stas wants to pay per use and scale simply. Options compared in the thread: one VM with generations, Fly Machines, Cloudflare Containers, Fargate, the table on the phone, microVMs, sandboxes. Astra's review added the off-machine journal, the reconciler and the spending guards.

## 1. Shape

```
iPhone ──HTTPS──► lobby (Fly app nat20-lobby: nat20 lobby, scales to zero, one volume)
   │               │  /signup /stories /open /account, accounts in SQLite on the volume
   │               ▼                                          ▲ ready, left (HTTPS)
   │        Fly Machines API ── create, one per game ──► game Machine (app nat20-tables: nat20 game)
   └──iroh──► nat20-relay ◄──────────────iroh──────────────   engine + loop + tools, one table
                                                                          journal ──► S3  s3://<bucket>/accounts/<account>/<run>/
```

- **The lobby** ("the front" until 2026-12-29, decision 0175) is a server of its own in the same binary (crate `nat20-lobby`, CON-73, 2027-01-01; this page first called it the table server in a lobby mode): accounts, sign-up (0139), `/open`, deletion, and routing. Fly starts it on a request and stops it when idle. Accounts live in SQLite on its one volume. A conditional insert enforces one open game per account (R3). No second store is needed while there is one lobby.
- **A game Machine** runs one table: the engine, the loop and the tools (0140). It is created from the image the lobby itself runs at `/open` (each deploy's image has a label of its own that never moves), in a separate Fly app, `nat20-tables`, that no `fly deploy` ever touches. A merge deploys only the lobby and publishes a new image. Games in play keep their Machines and their build until they end (R7, no generations).
- **Routing.** None of ours. The Machine dials our relay (CON-103), and the phone reaches it over iroh by the key in the link, pictures included (decision 0142, CON-104). The Machine has no public address, and the lobby has no part in a game while it goes on: a lobby that is deployed or asleep stops nobody. `fly-replay`, which this page first had here, is not used.
- **The Machine and the lobby** speak by two calls, both the Machine's (protocol §10.2): `ready`, with the link, once the relay knows it, and `left`, once the story is put away.
- **Size.** 512 MB to start (shared CPU). The peak memory of a full adventure decides the size (CON-76 measures it).

## 2. Records: journal during play, S3 by account

- A game Machine's disk is thrown away with it, so nothing waits for the end. During play the Machine writes its authoritative record (engine commands and outcomes, accepted tool calls and results, the guarded transcript; 0140 §7) to S3 in chunks, one per wake, under `accounts/<account>/<run>/`, each chunk secret-scanned before it leaves. The end writes `run.json` and a closing marker. A Machine that dies leaves its record up to the last wake.
- **No chunk lives only on the Machine.** The table starts the next wake only once the last wake's chunk is durable: stored in S3, or handed to the lobby. The lobby is the second home because it has a volume that outlives every game Machine.
  - A chunk the scan refuses goes to the lobby at once, onto its volume under `held/<account>/<run>/`, never to S3. The lobby lists held chunks for Stas (`fly ssh console`, then `nat20 held`) and never retries them (R8).
  - A failed S3 upload retries on the Machine with backoff for about 30 seconds. Then the Machine hands the chunk to the lobby, and the table goes on. The lobby keeps those chunks in an upload queue on its volume and owns their retries.
  - The lobby stops when idle, so the reconciler (§3) wakes it every 10 minutes while its queue is not empty.
  - Before a Machine exits (end, idle limit, `/stop`), it hands over anything still unsent and waits for the lobby's acknowledgement.
  - A Machine lost with its host costs the beat in hand: the story opens again from its save (`saves-design.md`, CON-150; until 2026-12-29 the game ended here). Its record stops at the last whole wake; only the wake in progress is missing.
- **Deletion (App Store 5.1.1(v)).** `DELETE /account` runs in this order, so no writer can recreate a record after the purge:
  1. Mark the account `deleting` in SQLite and revoke its token. This mark is durable. From here `/open`, reconnects and chunk handoffs (§2) refuse the account.
  2. Destroy the account's game Machine through the Fly API and wait until Fly reports it gone. Its in-flight uploads die with it.
  3. Drop the account's entries from the lobby's upload queue and held store.
  4. Delete everything under `accounts/<account>/` in S3.
  5. Delete the account row last.
  A failed step leaves the `deleting` mark, and the reconciler (§3) runs the deletion again from step 2 until it completes. There is no Git history to rewrite.
- **Stas's own games** (and all-AI runs on his Mac) still go to `nat20-runs` as today. A stranger's game reaches Git only if Stas copies it there by hand.
- **Langfuse** stays off for strangers' tables, as the spec's question 4 recommends. Under 0140 the model calls happen on the phone anyway, so the server has only tool calls to trace.
- **Access.** The game Machines hold an AWS key that can only write under the bucket's `accounts/` prefix. The lobby's key can also list and delete. Stas reads with his own credentials. The bucket is private, encrypted, and blocks public access.

## 3. Keeping the bill honest

- **Heartbeat and idle limit.** The phone's seat is the heartbeat; the Machine itself watches it (CON-74). Thirty minutes with no phone stops the table (R6): its last piece is stored, the story waits (`saves-design.md` §6) and the Machine exits.
- **Reconciler.** A scheduled Fly Machine, every 10 minutes, lists `nat20-tables` and stops any Machine with no heartbeat for 40 minutes or no matching open table in the lobby's database. A stuck game cannot run for days. On the same tick it wakes the lobby when the lobby's upload queue is not empty or an account is still marked `deleting`, and the lobby drains the queue and finishes the deletions (§2).
- **Caps.** At most N open games across the service (`--max-tables`, 8 to start) and one per account; past it, `/open` answers `host_busy`.
- **Spending alert.** A monthly limit and alert in Fly's billing. A budget alert on the AWS account for S3.

## 4. Deploy

- `deploy/fly/lobby/deploy.sh` builds one image of one commit on Fly's builder and puts the lobby on it; new games start from the same image. Game Machines are never updated in place.
- **When:** together with an app release, not at every merge. The app and the table refuse each other unless their seat wires are the same (the hash moved four times on 2026-12-30 and 31), and a friend's app changes only when TestFlight brings a new one. A job that deploys on its own comes once the two can differ.
- **Rollback:** `deploy.sh` with an earlier image. Games already open keep whatever they started on.
- No SSH, no OS, no Terraform for the host. Fly config lives in the repo as `deploy/fly/`. The S3 bucket, its keys and the budget alert are one small Terraform file (`deploy/aws/`), applied once by Stas.

## 5. Admin (R10)

Listing and stopping games and listing accounts run through `fly ssh console` on the lobby (`nat20 ls | stop | accounts`), never through a public route. The lobby's public listener has no `/admin` routes.

## 6. Cost (Astra's estimate, 512 MB, 2-hour games; Fly's and AWS's published rates, not a bill)

| Games a month | Fly | S3 |
|---|---|---|
| 10 | about $0.40 | cents |
| 100 | about $1.50 | cents |
| 1,000 | about $13 | under $1 |

At 1,000 games a month the service averages fewer than 3 games at once. The next step at scale is saves and recovery (CON-93), not another host.

## 7. What changes in the rows

CON-77 (deploys that keep games) becomes: image by digest, the lobby's new-game image, no generations. CON-78 (the host) becomes: `deploy/fly/` and `deploy/aws/`. New rows: the off-machine journal to S3 with deletion by account; the reconciler, caps and spending alerts. The 0140 rows replace the relay wire. All of them go in one rows PR after this one.

## 8. Regions

1. **Fly: `iad` (Ashburn, Virginia).** Stas, 2026-12-15: any US region. `iad` is Fly's largest US region and sits next to AWS `us-east-1`.
2. **S3: `us-east-1`**, beside `iad`, so a chunk upload stays inside one metro area. Any US region works if Stas's AWS account prefers another.
