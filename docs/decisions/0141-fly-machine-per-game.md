# 0141. One Fly Machine per game; players' records in S3 by account

- **Status:** Accepted; the host part (a Machine per game) superseded by [0191](0191-many-games-share-a-machine.md), records in S3 by account stand
- **Date:** 2026-12-14
- **Decided by:** Stas (thread "Choose cloud deploy hosting design", 2026-12-14: "I just want to pay per use… and scale simply", 21:55Z; "host Fly; players' games: AWS S3", 22:30Z), after Astra's review of the options. Supersedes the host and deploy parts of [0128](0128-one-cloud-host-with-sign-up.md) (EC2 by Terraform, generations, runs to Git).

## Context

0128 put every table on one EC2 host, with deploys as "generations" that drain. Stas then asked to pay per use and scale simply. 0140 keeps the engine, loop and tools on the server, so a game is still a process with state for its whole life, which rules out Lambda as it stands (CON-93 parks the serverless table after v1.0). App Store 5.1.1(v) asks that deleting an account delete its data, which a Git history of strangers' typed lines makes hard.

## Options

### Where games run
- **A. A Fly Machine per game, a front that scales to zero.** Pro: pay per second of play; a deploy never touches a game in play; no OS. Con: a new vendor; our code around the Machines API and `fly-replay`.
- B. One VM with generations (0128). Pro: designed, portable. Con: a fixed bill; the generation machinery is ours to run.
- C. Cloudflare Containers. Pro: per-game addressing built in. Con: the front becomes a Worker; restart behaviour unverified.
- D. Fargate, a task per game. Pro: all in AWS. Con: tens of seconds to start; an always-on front and a load balancer.
- E. The whole table on the phone. Con: tools and content leave continuous deployment (0140).

### Where strangers' records go
- **A. S3, by account prefix.** Pro: deletion is one prefix; no history to rewrite. Con: a second vendor beside Fly.
- B. Git with history rewrite. Con: force pushes; copies survive in clones.
- C. No player text in records. Con: Dina and the audit go blind on strangers' games.

## Decision

A and A. Design: `docs/design/cloud-host-fly-design.md`.

## Consequences

- No generations, reaper, Caddy or EC2. The front is the table server in a front mode; games run in a separate Fly app that `fly deploy` never touches, from an image pinned by digest.
- Records leave the game Machine during play, chunk by chunk, to S3; deletion removes the account's prefix. Stas's own runs still go to `nat20-runs`.
- A reconciler, a global cap and spending alerts guard the bill.
- CON-77 and CON-78 are rewritten and new rows added in the rows PR that follows.

## Revisit when

- More than one front is needed (the one-game-per-account check then needs a shared store).
- Fly's pricing or Machines API changes enough to break the cost table, or a game Machine is stopped by Fly while a game is in play more than once a month.
- Saves exist (CON-93): then a game can outlive its Machine.

## Sources

- `docs/design/cloud-host-fly-design.md`; decisions 0128, 0139, 0140; `docs/scope/cloud-deploy-spec.md`.
- Fly Machines and pricing docs (fly.io/docs); Astra's review in the thread, 2026-12-14.
