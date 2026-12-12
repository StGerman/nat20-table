# 0128. One cloud host runs many tables; a player opens one with an invite

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Proposed by Claude from the scope (`docs/scope/cloud-deploy-scope.md`) and design (`docs/design/cloud-deploy-design.md`); Stas decides on review. Stas named cloud deploy with several sessions in parallel a v1.0 need on 2026-12-11 and accepted the recommendation to draft it on 2026-12-12.

## Context

The Rust table already holds many tables by id in one process (rust-table design §5.3), but it runs on Stas's Mac, on his home network, and only `nat20 new` on that Mac opens a table. A stranger with an iPhone cannot play. A table seated by a phone holds no ChatGPT token (0105): the phone carries every model call, so a hosted table needs no hosted sign-in. The server can still read one for all-AI tables (`NAT20_CHATGPT_TOKEN_FILE`, `DirectTransport`); the cloud profile must refuse it.

## Options

### A. One always-on host, tables opened by invite, no accounts
- Pro: the smallest change: a public open-table route, a TLS link, an admin listener apart from it, an idle limit, an upload queue, a deploy. No player data beyond the run folder.
- Con: a restart under an open table ends it (no save), so deploys drain and no one opens a table while they wait; one host is one failure point.

### B. One host per table (a machine started per game)
- Pro: tables never share a process; a crash ends one game.
- Con: start-up per game, an orchestrator to write, and the many-tables design of §5.3 unused.

### C. Accounts on the server (Sign in with Apple or email)
- Pro: tables could be listed per person later, and saves could follow.
- Con: personal data on the host, a sign-in flow in the app, and nothing in v1.0 needs it; saving is out of scope.

### D. Stas's Mac reached from outside (a tunnel)
- Pro: no host at all.
- Con: the table is off whenever the Mac sleeps; strangers depend on his home machine.

## Decision

A. It is the only option that lets a stranger play when Stas's Mac is off without adding a system v1.0 does not need. TLS is terminated by Caddy in front of the server; `/admin` moves to its own loopback listener that Caddy never forwards, and is reached over SSH.

## Consequences

- The seat contract gains `OpenTable` and `POST /open` (Rule 1); the link gains `tls=1`; nat20-app builds `wss://` for it.
- The table is reachable from the internet for the first time: the open route answers one refusal for every bad invite and is rate-limited.
- Strangers' run folders go to the private runs repo, as ours do.
- Deploys run nightly or by hand; a drain waits for open tables to end, up to a 3-hour deadline that ends any table still open; one server process at a time.
- The cloud profile refuses `NAT20_CHATGPT_TOKEN_FILE`.
- Rows CON-a to CON-h in `tasks/cloud-deploy/` follow only after Stas accepts this record and the design.

## Revisit when

- Open tables per host reach the measured cap more than once a week: then a second host, or B.
- Players ask to keep a game across days: then saves, and with them C.
- OpenAI's terms rule out server-composed calls on a player's token (0105's own revisit).

## Sources

- `docs/scope/cloud-deploy-scope.md`, `docs/design/cloud-deploy-design.md`.
- `docs/design/rust-table-design.md` §5.3, §5.4; decision 0105; `crates/nat20-table/src/server.rs`, `link.rs`; nat20-app `Packages/TableKit/Sources/TableLink/TableLink.swift`.
