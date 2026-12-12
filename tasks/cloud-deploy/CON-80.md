---
type: Task
id: CON-80
title: "nat20-app: sign-up, account deletion and the table language"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.1 and §2.2, in StGerman/nat20-app: Sign in with Apple with a nonce, the account token in the Keychain, the sign-up screen with its one line that the game is recorded with the account id, account deletion in Settings, `/open` with the language taken from the phone's preferred languages (Russian if first, else English) and a switch in Settings for the next table, the `no_account`/`host_busy` lines, the idle-end and update-end lines, and a generic line for an unknown code. Vera (fallback) reads every one of these lines in English.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-g) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit row 7. Builds on the Rust table after the cutover (CON-55, CON-56).
