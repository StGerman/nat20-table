---
type: Task
id: CON-82
title: "Russian back at the Rust table, through the prompt"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: a live game on the Rust table plays in Russian when its table asks for `ru`: the agents' prompts carry the language (Stas's card of 2026-12-11: the Rust table is English only until after CON-56, and Russian comes back through the prompt, not as two languages in table code, F08 dropped in CON-56's Status); `nat20 new --lang ru` and `OpenTable { language: "ru" }` (CON-73) both reach it; one small live run in Russian passes the audit.

## Status

partial. The table half is in: `TableSource::Adventure` takes `language` (seat contract, additive), `nat20 new <adventure> --lang ru` and `nat20-dev play --lang ru` send it, and a Russian game tells the Narrator and the AI players to write in Russian (`agents::language`: the prompt's opening sentence, and a `## Language` part with the old TS rules, the pack's Russian names with their cases, the glossary, and each card's `## Voice in Russian` for its player); the seat follows it with the pack's `title_ru`, the party's `name_ru` in `hello` and the Russian words the seat code still keeps (`DEPRECATED(CON-87)`, they move to the app with CON-87). An English game names English, after the CON-60 exit run the_silent_mill-2026-12-19T07-10-06-090Z drifted into Lithuanian from its first scene summary on. Tests with no model check both prompts in both languages for every pack, and the Mill's Russian title, names and seat words. Left: one small live run in Russian that passes the audit; the Mac launcher's language for a live game is nat20-app's. Written 2026-12-12 with the cloud deploy rows: `docs/scope/cloud-deploy-scope.md` §8 answer 3 (Stas, 11:27Z: Russian and English) needs it for exit row 1's `ru` and for CON-81.
