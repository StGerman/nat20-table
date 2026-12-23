---
type: Task
id: CON-82
title: "Russian back at the Rust table, through the prompt"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: a live game on the Rust table plays in Russian when its table asks for `ru`: the agents' prompts carry the language (Stas's card of 2026-12-11: the Rust table is English only until after CON-56, and Russian comes back through the prompt, not as two languages in table code, F08 dropped in CON-56's Status); `nat20 new --lang ru` and `OpenTable { language: "ru" }` (CON-73) both reach it; one small live run in Russian passes the audit.

## Status

done 2026-12-19. table #866 brought Russian back through the prompts: `TableSource::Adventure` takes `language` (seat contract, additive), `nat20 new <adventure> --lang ru` and `nat20-dev play --lang ru` send it, a Russian game tells the Narrator and the AI players to write in Russian (`agents::language`: the opening sentence and a `## Language` part with the old TS rules, the pack's Russian names with their cases, the glossary and each card's `## Voice in Russian`), and the seat follows with the pack's `title_ru`, the party's Russian names in `hello` and the Russian seat words the table still keeps (`DEPRECATED(CON-87)`). An English game names English, after the CON-60 exit run the_silent_mill-2026-12-19T07-10-06-090Z drifted into Lithuanian. nat20-app #81 gave the Mac menu the table's language. The live run: all-AI Mill in Russian the_silent_mill-2026-12-19T08-50-19-115Z on 6a42d345 (nat20-runs ba14f28): 408 narration and speech lines, all Russian; audit 308 of 308 rolls cited, leak scan 0 of 1144, digest 245 of 245. It stopped at minute 34 on the ChatGPT plan's limit, before scene 6, after the storeroom's exit loaded the cellar and the yard again from scratch: a scene loop, not a language fault.

2026-12-23 (table PR "Russian names for creatures and things on the phone"): the Rust table left the situation's `shown` and `concentrationName` empty, so a Russian phone showed the engine's "Goblin Warrior" and "Torva" on the yard and the turn line (Stas's phone run of 2026-12-23); both are filled again, as the TS table did, and every SRD weapon, armour and light has a Russian name.
