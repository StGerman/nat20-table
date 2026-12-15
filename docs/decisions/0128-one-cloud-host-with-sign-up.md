# 0128. One cloud host runs many tables; players sign up with Apple; every merge deploys as a new generation

- **Status:** Accepted (Stas's `/lgtm` on table #718, 2026-12-12); the sign-up part superseded by [0139](0139-sign-in-with-chatgpt-only.md) (ChatGPT sign-in only), the host and deploy parts by [0141](0141-fly-machine-per-game.md) (a Fly Machine per game)
- **Date:** 2026-12-12
- **Decided by:** Proposed by Claude from the scope (`docs/scope/cloud-deploy-scope.md`) and design (`docs/design/cloud-deploy-design.md`). Stas named cloud deploy with several sessions in parallel a v1.0 need on 2026-12-11, accepted drafting it on 2026-12-12, and answered the draft's questions in its thread the same day (11:27Z): a simple sign-up for telemetry, AWS by Terraform, Caddy, 30 minutes idle, continuous deployment with hot reload, the App Store rather than TestFlight. Accepted by Stas's `/lgtm` on table #718, 2026-12-12.

## Context

The Rust table already holds many tables by id in one process (rust-table design §5.3), but it runs on Stas's Mac, on his home network, and only `nat20 new` on that Mac opens a table. A stranger with an iPhone cannot play. A table seated by a phone holds no ChatGPT token (0105): the phone carries every model call, so a hosted table needs no ChatGPT sign-in. The server can still read one for all-AI tables (`NAT20_CHATGPT_TOKEN_FILE`, `DirectTransport`); the cloud profile must refuse it.

## Options

### Where the tables run
- **A. One always-on host, many tables per process.** Pro: the many-tables design of §5.3 as built. Con: one host is one failure point.
- B. One machine per table. Pro: a crash ends one game. Con: an orchestrator to write and start-up per game.
- C. Stas's Mac reached through a tunnel. Pro: no host. Con: off whenever the Mac sleeps.
- D. Vercel. Con: functions, not a process that holds WebSockets and engine threads for two hours.

### Who may open a table
- **A. Sign in with Apple, an account per player.** Pro: one tap; tells us who plays (Stas wants telemetry); satisfies App Store 4.8. Con: personal data (an id and an email, often a relay address), a privacy policy and in-app deletion.
- B. Email with a code. Con: we send mail; a code screen.
- C. Invite codes, no accounts (the first draft). Con: no idea who plays.

### How a merge reaches the host
- **A. Generations: the new build takes new tables at once, old builds keep theirs until they end; tables routed by a generation prefix in their id through a Caddy config that never changes.** Pro: every merge is live within minutes and no game is ended or disconnected by it. Con: several processes for a while after busy days; a port handover on each deploy.
- B. One process, nightly drain. Con: new tables refused for hours; not what Stas asked.
- C. In-process code reload. Con: needs the game's state to survive a code swap, which is a save system; out of scope.

## Decision

A, A and A: one EC2 host set up by Terraform and cloud-init, Caddy for TLS in front, `/admin` on its own loopback listener per generation; players sign up with Apple and open one table at a time; every merge to main deploys as a new generation.

## Consequences

- The seat contract gains `SignUp`, `SignedUp`, `OpenTable`, `AccountList`, new error codes and optional fields (Rule 1); the link gains `tls=1`; nat20-app builds `wss://`, signs in with Apple and offers account deletion.
- The table is reachable from the internet for the first time, and holds personal data for the first time: an account record and its id in run folders and Langfuse.
- Strangers' run folders go to the private runs repo, as ours do.
- The cloud profile refuses `NAT20_CHATGPT_TOKEN_FILE`.
- Rows CON-a to CON-i in `tasks/cloud-deploy/` follow only after Stas accepts this record and the design.

## Revisit when

- Open tables reach the host's measured cap more than once a week: a second host, or B.
- Players ask to keep a game across days: then saves, and with them in-process reload becomes possible.
- OpenAI's terms rule out server-composed calls on a player's token (0105's own revisit).
- The app reaches Android or the web: Sign in with Apple no longer covers every player.

## Sources

- `docs/scope/cloud-deploy-scope.md`, `docs/design/cloud-deploy-design.md`; Stas's answers in the project thread "Plan cloud deploy for many tables", 2026-12-12 11:27Z.
- `docs/design/rust-table-design.md` §5.3, §5.4; decision 0105; `crates/nat20-table/src/server.rs`, `link.rs`; nat20-app `Packages/TableKit/Sources/TableLink/TableLink.swift`.
