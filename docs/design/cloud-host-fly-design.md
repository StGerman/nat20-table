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

- A game Machine's disk is thrown away with it, so nothing waits for the end. After every save the Machine puts one object, a **piece**, into `accounts/<account>/<story>/<opening>/`: what every file of the run's folder has gained since the piece before (`crates/nat20-lobby/src/pieces.rs`). The pieces of an opening, laid down in order, are the folder again. Its first piece holds everything, so an opening needs no other.
- **The game never waits for S3.** A piece S3 did not take is no piece: the next one holds what it held. Once the player has gone, the Machine tries for up to an hour to send the last one, and 20 seconds when Fly is taking it. What can be lost is what was played since the last piece, and only when S3 and the Machine fail at the same time.
- **No key on a game's Machine.** The lobby has the only key. It gives a Machine a form that uploads into its own folder and no other for a day, and links that read its story for an hour (protocol §10.2).
- **A credential is masked, not held back.** The patterns the runs' upload refuses a record for (`crates/nat20-table/src/secrets.rs`) put an `x` for each letter of what they find before a piece leaves. Nothing moves, so the save still opens, and nothing unscanned is sent (spec R8).
- **Changed 2027-01-01 (CON-76, Claude).** This section first had the next wake wait until the last piece was stored or handed to the lobby; an upload queue and a folder of held pieces on the lobby's volume, with `nat20 held`; and an AWS key on each game's Machine. Pieces that catch up by themselves and masking need none of it, and the lobby can sleep through a whole game.
- **Deletion (App Store 5.1.1(v)).** `DELETE /account` runs in this order, so no writer can recreate a record after the purge:
  1. Mark the account `deleting` in SQLite and revoke its token. This mark is durable. From here `/open`, reconnects and chunk handoffs (§2) refuse the account.
  2. Destroy the account's game Machine through the Fly API and wait until Fly reports it gone. Its in-flight uploads die with it.
  3. Delete everything under `accounts/<account>/` in S3.
  4. Delete the account row last.
  A failed step leaves the `deleting` mark, and the reconciler (§3) runs the deletion again from step 2 until it completes. There is no Git history to rewrite.
- **Stas's own games** (and all-AI runs on his Mac) still go to `nat20-runs` as today. A stranger's game reaches Git only if Stas copies it there by hand.
- **Langfuse** stays off for strangers' tables, as the spec's question 4 recommends. Under 0140 the model calls happen on the phone anyway, so the server has only tool calls to trace.
- **Access.** The lobby's key can read, write, list and delete under the bucket's `accounts/` prefix, and nothing else in the account. Stas reads with his own credentials. The bucket is private, encrypted, and blocks public access.

## 3. Keeping the bill honest

- **Heartbeat and idle limit.** The phone's seat is the heartbeat; the Machine itself watches it (CON-74). Thirty minutes with no phone stops the table (R6): its last piece is stored, the story waits (`saves-design.md` §6) and the Machine exits.
- **Tidying.** As the lobby starts and every 10 minutes while it is awake, it compares the tables in its book with the Machines in `nat20-tables`. A Machine that is no account's table is stopped; a table whose Machine is gone gives its place back; deletions that could not be finished go on (§2).
- **At most 12 hours a Machine.** Then the story is put away as if the player had left, and Continue opens it on a new one. A game that hangs ends itself after 14, by a thread that waits for nothing else, so no game needs the lobby to end.
- **Once a day somebody asks.** The lobby sleeps when nobody plays, so a GitHub workflow in nat20-infra asks it for a nonce every day, and it tidies. This replaces the ten-minute reconciler with its heartbeat (changed 2027-01-01, CON-100, Claude): Fly schedules nothing shorter than an hour, and a heartbeat would keep the lobby awake through every game.
- **Caps.** At most N open games across the service (`--max-tables`, 8 to start) and one per account; past it, `/open` answers `host_busy`. Eight Machines that never stopped would cost about $26 a month.
- **Spending alert.** Fly's own billing alert, and a budget alert on the AWS account for S3 (`aws/` in nat20-infra).

## 4. Deploy

- `deploy/fly/lobby/deploy.sh` builds one image of one commit on Fly's builder, keeps it with `nat20-tables`, whose token is the only one the lobby has, and puts the lobby on it; new games start from the same image. Game Machines are never updated in place.
- **When:** every merge, by itself (Stas, 2027-01-02: "a rollout of fresh master on its own"; decision [0187](../decisions/0187-every-merge-is-deployed-and-an-app-gets-its-own-build.md), CON-167). Once `ci` is green on a commit of main, `.github/workflows/cloud.yml` runs `deploy.sh`, one deploy at a time. Merges that come meanwhile make one deploy, of the last of them, and one that changes only docs or tasks makes none.
- **Which build an app gets.** The app and the table refuse each other unless their wires are the same, and a friend's app is as old as its last update. So the app names its wires as it asks for a table, the lobby's book knows which image of which deploy speaks what, and the table starts from the one deployed last of those that fit (protocol §10.1). A build keeps its age when it is deployed again, so after a rollback a story that the later build played waits for the next one instead of being opened by a build that may not read its save. When a wire has moved, a friend's app stays on the last build before that until TestFlight brings a new one.
- **Old images stay as long as somebody needs them.** Fly promises to keep an image only while a Machine has it. So for the wires an app asked with in the last 90 days, the life of a TestFlight build, the lobby keeps one Machine in `nat20-tables` that never runs and only holds that image; it costs its disk, cents a month, and one of the Machines Fly allows us. The newest image needs none, since the lobby runs it.
- **A story never goes back a build.** An earlier build may not read a later one's save and would end the story, so the lobby refuses it (`other_build`), and the app says that it has to be updated. Forward it goes as the saves design has it (`saves-design.md` §4, §5).
- **Two checks before anybody is given a build:** the image is not made unless it loads every adventure from its own files, and a lobby that does not answer on it goes back to the image before.
- **What it does not catch:** a deploy starts the lobby anew, so a table that was just being opened has to be asked for again, which loses nothing; and an adventure that is newer than an old app's image is offered to that app too, and answers `unavailable`.
- **Rollback:** `deploy.sh` with an earlier image, and the workflow `cloud` disabled until main is mended, or the next merge deploys it again. Games already open keep whatever they started on.
- No SSH, no OS, no Terraform for the host. Fly config lives in the repo as `deploy/fly/`. The S3 bucket, its user and the budget alert are one small Terraform file, which lies with the whole first setup in the private repository [StGerman/nat20-infra](https://github.com/StGerman/nat20-infra), `aws/` (Stas, 2027-01-02): nothing there depends on a commit of the table.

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

CON-77 (deploys that keep games) becomes: image by digest, the lobby's new-game image, no generations. CON-78 (the host) becomes: `deploy/fly/` and nat20-infra's `aws/`. New rows: the off-machine journal to S3 with deletion by account; the reconciler, caps and spending alerts. The 0140 rows replace the relay wire. All of them go in one rows PR after this one.

## 8. Regions

1. **Fly: `iad` (Ashburn, Virginia).** Stas, 2026-12-15: any US region. `iad` is Fly's largest US region and sits next to AWS `us-east-1`.
2. **S3: `us-east-1`**, beside `iad`, so a chunk upload stays inside one metro area. Any US region works if Stas's AWS account prefers another.
