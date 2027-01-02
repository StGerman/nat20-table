---
type: Milestone
title: "Cloud deploy"
description: "A Fly Machine per game, players signed up with ChatGPT, the agents on the phone and the tools on the server, records in S3 by account, every merge deployed without touching games in play; a v1.0 need; no number until Stas gives one"
state: open
---

# Goal

Cloud deploy: one of the four v1.0 needs in `docs/roadmap.md` "Order now" ("named a v1.0 need 2026-12-11" in its Order table). Stas, in the thread of 2026-12-11: at 18:18Z cloud deploy and several sessions in parallel were missing from every roadmap and he wants them in; at 18:38Z v1.0 depends on cloud deploy. The sessions are kept in this box as Claude's reading; whether they gate v1.0 is not decided. The product spec is `docs/scope/cloud-deploy-spec.md`. Sign-up is decided in decision 0139 (ChatGPT only), the model call in 0140 (agents on the phone, tools on the server; `docs/design/agents-on-device-design.md`), hosting and records in 0141 (a Fly Machine per game, S3 by account; `docs/design/cloud-host-fly-design.md`). These supersede 0128's sign-up, host and deploy parts.

# Exit criterion

`docs/scope/cloud-deploy-scope.md` §4, rows 1 to 11, each naming its lowest layer (decision 0080), under the spec `docs/scope/cloud-deploy-spec.md`; designs `docs/design/cloud-host-fly-design.md` and `docs/design/agents-on-device-design.md`; decisions 0139, 0140, 0141. Rows 8 to 10 are played on one cloud build, the friend's evening last.

Row 10's "App Store" reads TestFlight, by Stas's word of 2026-12-19 (TestFlight first, the App Store release when deploy is ready) and 2027-01-01 20:55Z (friends get the game through TestFlight). The App Store release and OpenAI's answer to the interest form gate the store release, not this exit: Stas, 2026-12-19, said that the answer does not hold up the ChatGPT sign-in of an open-source app. The scope, the spec and decision 0128 still say App Store; proposed: a short record that supersedes that line.

# Tasks

Scope §9's letters map to ids: CON-a CON-73, CON-b CON-74, CON-c CON-75, CON-d CON-76, CON-e CON-77, CON-i CON-78, CON-f CON-79 (nat20-app), CON-g CON-80 (nat20-app), CON-h CON-81 (the exit). Renumbered from CON-60..CON-69 in table #735 (CON-60 was the studio move's; CON-70 to CON-72 were taken on main or in table #734). Added with the rows: CON-82 (Russian back at the Rust table), which no letter named but answer 3 needs. Added 2026-12-15 for decisions 0140 and 0141: CON-94 to CON-99 (the agents on the phone) and CON-100 (the reconciler, caps and spending alerts). Added 2027-01-02: CON-167 (every merge goes to the cloud by itself, decision 0187), before the TestFlight build. Added 2026-12-17 for decision 0142 (iroh for every table): CON-101 (the table over iroh), CON-102 (the phone dials by key), CON-103 (our relay on Fly), CON-104 (cloud tables over iroh), CON-105 (Stas sees every open table).

Build order since 2027-01-01, one thread (Stas, 21:01Z, «Сразу всё облако»: the whole milestone first, no small server and no tables on his Mac meanwhile):

1. CON-73, being built now.
2. CON-77 (`/open` is CON-73's) and CON-104, after CON-77 and CON-103, whose picture on Stas's iPhone on cellular is still to be measured.
3. CON-76, CON-150 and CON-74. CON-150 is after CON-73, CON-76 and CON-78: its tests run against a stand-in, its night on Fly waits on CON-78 in group 4. CON-74 hands its unsent chunks over through CON-76.
4. CON-78 (Stas: `terraform apply` and the first Fly app setup, once) and CON-100, after CON-77 and CON-78.
5. CON-129, which waits on no open row, and CON-144, after CON-73.
6. CON-80, after CON-73, with what the app needs for TestFlight.
7. The TestFlight build (Stas: the app record in App Store Connect and the friends' addresses), then CON-81, the exit.

Not in the list: what is left of CON-94, CON-95, CON-96, CON-98, CON-102 and CON-103 (partial) and CON-99, of which CON-81 waits on CON-94 to CON-99; CHR-35 and CON-105, which CON-81 does not name.

Proposed, Stas's call: close CON-75 and CON-79 as `wont-do`. Every table is reached over iroh, encrypted end to end (decision 0142), the lobby's routes are plain HTTPS and need no table link, and a developer's `host`/`port` link stays `ws://`. Exit row 4's `wss://` half goes with them; its home-network half stays.

Your stories (`docs/design/your-stories-design.md`, decision 0175) adds CON-143 (the app over Mac tables, needs nothing else), CON-144 after CON-73, and CHR-35; it widens CON-73 and CON-80 and raises CON-129 to P1. Saves (`docs/design/saves-design.md`, decision 0176) add CON-146 to CON-151, to be built now beside them (Stas, 2026-12-29 22:47Z): CON-146 first, then CON-147, CON-148 and CON-149, which need nothing in the cloud; CON-151 with CON-148 and CON-149; CON-150 after CON-73, CON-76 and CON-78.

Many games on one Machine (`docs/design/many-games-one-machine-design.md`, decision 0191, which supersedes 0141's Machine per game) adds CON-168 to CON-172, in that order, to be built now (Stas, 2027-01-02). CON-170 waits on CON-167; CON-172 on Fly's Machine limit. The friends' release waits on none of them.

# Status

open, no number; in "Now" since 2027-01-01. Rows on 2027-01-01: 32, of them 11 done, 14 partial, 7 todo. Scope, design and decision 0128 merged in table #718 on Stas's `/lgtm` (2026-12-12), with his answers of 11:27Z and 17:55Z and his review comment on the table's language. Rows written the same day. Scope, design and 0128 marked Accepted in table #736. Place in the order: `docs/roadmap.md`, "Order now". Rows rewritten on 2026-12-15 for decisions 0139, 0140 and 0141.
