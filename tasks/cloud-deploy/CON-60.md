---
type: Task
id: CON-60
title: "Sign-up with Apple, accounts and the open-table route"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.1 and §2.2, contract first (Rule 1): `SignUp`/`SignedUp`, `OpenTable`, `AccountDeleted`, `AccountList`, `Drain`/`Draining`, the new `AdminErrorCode`s (`no_account`, `host_busy`, `bad_sign_in`), optional `TableList.held`, `TableInfo.generation`, `ServerFile.admin_port`/`generation`, fixtures in `contract/seat/` and a CHANGELOG line; then `POST /signup` (Apple identity token checked against Apple's keys, nonce, both bundle ids; crate `jsonwebtoken`), `POST /open` (one open table per account, given back when asked again; `language` en or ru), `DELETE /account`, `accounts.json` (0600, temp file + rename), the per-address rate limit behind `--behind-proxy`, `/admin` on its own loopback listener that refuses any request carrying `X-Forwarded-For`, the host cap `--max-tables` (8 until CON-64 measures) answering `host_busy`, `last_seen` and `tables_opened` on the account and `nat20 accounts` over SSH, the cloud profile refusing `NAT20_CHATGPT_TOKEN_FILE`, the account id in `run.json` and as the Langfuse user id; a test that no `Bearer`, token, JWT or Apple identity token reaches a run folder or a log.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-a) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit rows 1 and 5. Builds on the Rust table after the cutover (CON-55, CON-56). Row 1's `ru` table also needs CON-69 (Russian back at the Rust table).
