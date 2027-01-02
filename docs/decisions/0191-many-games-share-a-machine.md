# 0191. Many games share a Fly Machine: a host of one build starts a process for each game

- **Status:** Accepted. It supersedes the host part of [0141](0141-fly-machine-per-game.md) (one Fly Machine per game); 0141's records in S3 by account stand.
- **Date:** 2027-01-02
- **Decided by:** Stas (project thread, 2027-01-02, a decision card: "Accept, build now"), on Claude's proposal, which he asked for the same day: a Machine for every session is too fat; what do we do at thousands of users? Design: `docs/design/many-games-one-machine-design.md`.

## Context

0141 gave each game its own Fly Machine, so that a deploy never touches a game, a crash ends one game, and play is paid by the second. It named saves as its signal to revisit. Saves exist now (0176): a story is stored in S3 after every beat and opens on any Machine, so a lost Machine costs the beat in hand. Main is deployed at every merge, and each app gets the newest build that speaks its wires (0187, table #1260), so several builds have games at once.

Checked on 2027-01-02, with scripted games and no model, not on Fly: a game as its own process uses 45 MB of its own after a whole Mill, and 18 to 20 MB as one of many in one process; a real game's peak is unmeasured. A game is nearly always idle, since the model calls run on the phone (0140). Fly creates one Machine a second for an app, and allows Stas's account 3 Machines (50 is the usual default).

## Options

### Leave it: a Machine per game
- Pro: built and tested; each stranger's game in its own microVM; carries friends.
- Con: Machines, Fly's Create rate and the bill all grow with every game: about $1,100 a month for each 300 games held at once, and the Create rate is met near 3,000 (estimate).

### A. Many games in one process on a host
- Pro: the least memory, about 32 games on 2 GB (estimate).
- Con: an abort, a stack overflow or the kernel's memory killer ends every game on the host, and a game that spins cannot be stopped alone; strangers share an address space; two process-wide things in the table must change; a host can never run two builds.

### B. A host program starts one `nat20 game` process for each game
- Pro: a game's fault stays its own; `nat20 game` is unchanged; each game has its own Unix user and folder; a host could later run several builds.
- Con: about twice A's memory, 16 games on 2 GB (estimate); a new program that can fail for 16 games at once; one kernel for strangers; the lobby calls a host, where nothing called a Machine before.

### Builds: 1. a host runs one build, its image; 2. a host runs any build from a folder it fetches
- 1, pro: nothing new to publish or trust, and a deploy touches no host. Con: one partly filled host for each build in play, which at friends' scale is every host.
- 2, pro: friends share one host; the Machines that only keep an image (0187) go. Con: the binary reads its files at the paths it was built at; a host that downloads and runs code; a publish step.

## Decision

B with 1. A host is one Fly Machine made from one build's image; `nat20 host` on it starts today's `nat20 game` as a process for each game the lobby sends, 16 on 2 shared vCPUs and 2 GB to start; a host goes when it has been empty for 5 minutes. B beats A because a story whose save crashes its game must not take 15 strangers with it each time its player presses Continue, and because the tested program stays as it is. 1 beats 2 because 2's gain is cents until hundreds play at once.

## Consequences

- At friends' scale nothing visible changes: with merges many times a day each game mostly sits alone on a host of its own build, at 1.8 cents an hour against 0.5. At thousands: about 16 times fewer Machines and about a quarter of the bill (estimate).
- A lost host touches up to 16 games; each loses at most the beat in hand and opens again from S3.
- The lobby's `Games` gets a new implementation that places games on hosts, and its book learns hosts; a host wire is added to `nat20-seat-contract` (Rule 1). `nat20 game`, the pieces, the phone's wires and the app do not change. Table #1260 merges as it is.
- `cloud-host-fly-design.md` §1, §3 and §6 are rewritten; the rows are CON-168 to CON-172.

## Revisit when

- A third of host-hours in a week are hosts with one game while another host runs, or the Machines that keep images plus the hosts reach 80% of Fly's limit: then builds as folders (2).
- The hosts' bill passes about $500 a month: measure real games, then A.
- The measurement on Fly shows the last of 16 stories of a lost host waiting more than 100 s: fewer games a host, or `performance` CPUs.
- A game is shown to have read or harmed another on its host: back to a Machine per game for strangers.

## Sources

- `docs/design/many-games-one-machine-design.md` (the measurements in §6, cost in §11, what breaks next in §12).
- Decisions 0128, 0140, 0141, 0142, 0176, 0187; `docs/design/saves-design.md` §6.
- Fly: https://docs.fly.io/about/pricing, https://docs.fly.io/machines/cpu-performance, https://docs.fly.io/machines/api/working-with-machines-api, https://community.fly.io/t/is-the-maximum-of-50-machines-correct/26432.
