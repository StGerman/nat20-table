---
type: Milestone
title: "Cloud deploy"
description: "The table on one AWS host, many tables in parallel, players signed up with Apple, every merge deployed as a new generation; a v1.0 need; no number until Stas gives one"
state: open
---

# Goal

Cloud deploy: one of the four v1.0 needs in `docs/roadmap.md` "Order now" ("named a v1.0 need 2026-12-11" in its Order table). Stas, in the thread of 2026-12-11: at 18:18Z cloud deploy and several sessions in parallel were missing from every roadmap and he wants them in; at 18:38Z v1.0 depends on cloud deploy. The sessions are kept in this box as Claude's reading; whether they gate v1.0 is not decided. Nothing about its architecture, hosting or cost is decided.

# Exit criterion

`docs/scope/cloud-deploy-scope.md` §4, rows 1 to 10, each naming its lowest layer (decision 0080); design `docs/design/cloud-deploy-design.md`; decision 0128. Rows 8 to 10 are played on one cloud build, the friend's evening last.

# Tasks

Scope §9's letters map to ids: CON-a CON-73, CON-b CON-74, CON-c CON-75, CON-d CON-76, CON-e CON-77, CON-i CON-78, CON-f CON-79 (nat20-app), CON-g CON-80 (nat20-app), CON-h CON-81 (the exit). Renumbered from CON-60..CON-69 in table #735 (CON-60 was the studio move's; CON-70 to CON-72 were taken on main or in table #734). Added with the rows: CON-82 (Russian back at the Rust table), which no letter named but answer 3 needs.

Order (design §4): CON-73 and CON-75 first (they carry the contract), then CON-74, CON-76, CON-77 and CON-78 side by side; CON-79 after CON-75 merges (it needs `tls=1`), CON-80 after CON-73; CON-82 any time after CON-56; CON-81 last. All wait on the cutover (CON-55, CON-56); CON-81 also on the store release, CON-82 and a read of OpenAI's terms (design §2.11).

# Status

open, no number. Scope, design and decision 0128 merged in table #718 on Stas's `/lgtm` (2026-12-12), with his answers of 11:27Z and 17:55Z and his review comment on the table's language. Rows written the same day. The three merged records still say Proposed in their headers and the decision index; 0128 says "Accepted on merge", and the flip to Accepted waits for a small docs PR with Stas's `/lgtm`. Place in the order: `docs/roadmap.md`, "Order now".
