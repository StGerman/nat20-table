---
type: Task
id: CON-73
title: "Sign-up with ChatGPT, accounts and the open-table route"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: Decision 0139 and `docs/design/cloud-host-fly-design.md` §1 to §2, contract first (Rule 1): the sign-up, nonce, open-table and account-deletion messages and the `AdminErrorCode`s `no_account`, `host_busy` and `bad_sign_in`, fixtures in `contract/seat/` and a CHANGELOG line. Then, on the lobby: `GET /nonce` (single use, short-lived); `POST /signup` with the ChatGPT ID token and the client id the app was issued, checked for signature against OpenAI's published keys, issuer, audience equal to that client id, expiry and the unconsumed nonce; the account token issued once, stored hashed in SQLite on the lobby's volume, never logged; `POST /open` with its three asks, `continue`, `new` and `arrivals` (one table running per account by a conditional insert, given back when asked again; many stories per account; `language` en or ru); `GET /stories` and `GET /adventures`, which start no Machine (`docs/design/your-stories-design.md` §5, decision 0175); `DELETE /account` in 0141's order (`deleting` mark and token revoked first, the game Machine destroyed and awaited, queued and held chunks dropped, S3 purged, the row last); the cap `--max-tables` (8 to start) answering `host_busy`; `last_seen` and `tables_opened` on the account and `nat20 accounts` over `fly ssh console`; no `/admin` route on the public listener; the cloud profile refusing `NAT20_CHATGPT_TOKEN_FILE`; the account id in `run.json`. A test that no account token, ID token or `Bearer` reaches a run record or a log.

## Status

partial. 2027-01-01, the first PR: the wire (`nat20-seat-contract`'s `lobby`, with refusals of its own, `LobbyError`, where this row said `AdminErrorCode`: the Mac's launcher reads that one and never meets the lobby), fixtures in `contract/seat/lobby/`, and the lobby itself as the crate `nat20-lobby`: nonce, sign-up, stories, adventures, `/open`, both deletions, the cap. Where tables run and where records lie are two traits, pretended in its tests. An adventure is offered by `offer` in its skeleton (order, one line in English and Russian); the studio has none yet, so the three lines are still to be written there (Zoya, then Vera). Left, with CON-77, which gives the lobby something to run on: the command that serves it and `nat20 accounts`, the account id in `run.json`, the cloud profile that refuses `NAT20_CHATGPT_TOKEN_FILE`, and the scan of a run's record and log for the sign-in's id, address and name. A hero of one's own in `/open` is CON-144.

Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-a); rewritten 2026-12-15 for decisions 0139 (ChatGPT sign-in only, replacing Sign in with Apple) and 0141 (a Fly lobby server with SQLite, no generations, no Langfuse for strangers). Exit rows 1 and 5. Builds on the Rust table after the cutover (CON-55, CON-56). Row 1's `ru` table also needs CON-82. Widened 2026-12-29 for Your stories (decision 0175): two devices asking for two stories leave one table running and both on the list; the heroes are CON-144.
