---
type: Task
id: CON-82
title: "Russian back at the Rust table, through the prompt"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: a live game on the Rust table plays in Russian when its table asks for `ru`: the agents' prompts carry the language (Stas's card of 2026-12-11: the Rust table is English only until after CON-56, and Russian comes back through the prompt, not as two languages in table code, F08 dropped in CON-56's Status); `nat20 new --lang ru` and `OpenTable { language: "ru" }` (CON-73) both reach it; one small live run in Russian passes the audit.

## Status

todo. Written 2026-12-12 with the cloud deploy rows: `docs/scope/cloud-deploy-scope.md` §8 answer 3 (Stas, 11:27Z: Russian and English) needs it for exit row 1's `ru` and for CON-81, and no open task owned it. Waits on CON-56.
