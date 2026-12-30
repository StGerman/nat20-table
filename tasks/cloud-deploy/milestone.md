---
type: Milestone
title: "Cloud deploy"
description: "A Fly Machine per game, players signed up with ChatGPT, the agents on the phone and the tools on the server, records in S3 by account, every merge deployed without touching games in play; a v1.0 need; no number until Stas gives one"
state: open
---

# Goal

Cloud deploy: one of the four v1.0 needs in `docs/roadmap.md` "Order now" ("named a v1.0 need 2026-12-11" in its Order table). Stas, in the thread of 2026-12-11: at 18:18Z cloud deploy and several sessions in parallel were missing from every roadmap and he wants them in; at 18:38Z v1.0 depends on cloud deploy. The sessions are kept in this box as Claude's reading; whether they gate v1.0 is not decided. The product spec is `docs/scope/cloud-deploy-spec.md`. Sign-up is decided in decision 0139 (ChatGPT only), the model call in 0140 (agents on the phone, tools on the server; `docs/design/agents-on-device-design.md`), hosting and records in 0141 (a Fly Machine per game, S3 by account; `docs/design/cloud-host-fly-design.md`). These supersede 0128's sign-up, host and deploy parts.

# Exit criterion

`docs/scope/cloud-deploy-scope.md` §4, rows 1 to 10, each naming its lowest layer (decision 0080), under the spec `docs/scope/cloud-deploy-spec.md`; designs `docs/design/cloud-host-fly-design.md` and `docs/design/agents-on-device-design.md`; decisions 0139, 0140, 0141. Rows 8 to 10 are played on one cloud build, the friend's evening last.

# Tasks

Scope §9's letters map to ids: CON-a CON-73, CON-b CON-74, CON-c CON-75, CON-d CON-76, CON-e CON-77, CON-i CON-78, CON-f CON-79 (nat20-app), CON-g CON-80 (nat20-app), CON-h CON-81 (the exit). Renumbered from CON-60..CON-69 in table #735 (CON-60 was the studio move's; CON-70 to CON-72 were taken on main or in table #734). Added with the rows: CON-82 (Russian back at the Rust table), which no letter named but answer 3 needs. Added 2026-12-15 for decisions 0140 and 0141: CON-94 to CON-99 (the agents on the phone) and CON-100 (the reconciler, caps and spending alerts). Added 2026-12-17 for decision 0142 (iroh for every table): CON-101 (the table over iroh), CON-102 (the phone dials by key), CON-103 (our relay on Fly), CON-104 (cloud tables over iroh), CON-105 (Stas sees every open table).

Order: CON-94 (rig R2, after AGT-181) first, then CON-95, whose test with no model gates CON-96 to CON-99 (0140 §9). CON-73 and CON-75 carry the seat contract and go early, beside them; CON-74, CON-76, CON-77 and CON-78 side by side after them, CON-100 after CON-77 and CON-78; CON-79 after CON-75 merges (it needs `tls=1`), CON-80 after CON-73; CON-82 any time after CON-56; CON-101 any time (it serves the table on a player's own Mac too), CON-102 with CON-98, CON-103 beside CON-78, CON-104 after CON-77 and CON-103, CON-105 after CON-101 and CON-73; CON-81 last. All wait on the cutover (CON-55, CON-56); CON-81 also on the store release, CON-82 and OpenAI's answer to the interest form.

Your stories (`docs/design/your-stories-design.md`, decision 0175) adds CON-143 (the app over Mac tables, needs nothing else), CON-144 after CON-73, and CHR-35; it widens CON-73 and CON-80 and raises CON-129 to P1. Saves (`docs/design/saves-design.md`, decision 0176) add CON-146 to CON-151, to be built now beside them (Stas, 2026-12-29 22:47Z): CON-146 first, then CON-147, CON-148 and CON-149, which need nothing in the cloud; CON-151 with CON-148 and CON-149; CON-150 after CON-73, CON-76 and CON-78.

# Status

open, no number. Scope, design and decision 0128 merged in table #718 on Stas's `/lgtm` (2026-12-12), with his answers of 11:27Z and 17:55Z and his review comment on the table's language. Rows written the same day. Scope, design and 0128 marked Accepted in table #736. Place in the order: `docs/roadmap.md`, "Order now". Rows rewritten on 2026-12-15 for decisions 0139, 0140 and 0141.
