---
type: Task
id: CON-80
title: "nat20-app: sign-up with ChatGPT, account deletion and the table language"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: Decision 0139, in StGerman/nat20-app: the app keeps the ID token from the ChatGPT sign-in (`TokenClient` drops it today), fetches the server's nonce, posts the ID token with its issued client id, and keeps the account token in the Keychain; the sign-up screen with its one line that the game is recorded with the account id; account deletion in Settings; `/open` with the language taken from the phone's preferred languages (Russian if first, else English) and a switch in Settings for the next table; the New story screen, which asks who you play and which story, and the cloud stories in Your stories (`docs/design/your-stories-design.md`, on top of CON-143); the `no_account`, `host_busy` and `bad_sign_in` lines, the idle-end line, the needs-an-update line (0140 §6), and a generic line for an unknown code. Vera (fallback) reads every one of these lines in English.

## Status

partial, 2027-01-02: in the app with app #198: sign-up, the New story page, cloud stories and heroes, account deletion and the language. Which stories are offered: studio #82. Left: a look at it on a phone against the real lobby.

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-g); rewritten 2026-12-15 for decision 0139 (ChatGPT sign-in only; Sign in with Apple only if App Review asks under 4.8). Exit row 7. Builds on the Rust table after the cutover (CON-55, CON-56) and on CON-73. Widened 2026-12-29 for Your stories (decision 0175).
