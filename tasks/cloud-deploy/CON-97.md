---
type: Task
id: CON-97
title: "Prompt packs the phone downloads"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §6: the prompt files, briefing templates, tool definitions and each tool's settlement rule in a pack versioned on four axes (template language, variables, tool schemas, result types), served at `GET /table/{id}/pack/{version}`; the Narrator's prompt that `dm.rs` builds today moves into templates with typed variables; a table opens only on a pack the app supports and keeps that pack for its life; a change inside a supported version ships with the next merge.

## Status

done, 2026-12-26: the briefing templates came first (`BriefingLine`, `prompts/briefing.md`), then the pack. The Narrator's and the players' own prompts are pieces: the table picks the parts and their values (`agents/dm_prompt.rs`, `agents/player.rs`), and the runtime writes the text from `prompts/dm-rules.md`, `player-rules.md`, `language.md`, `dm.md` and `player.md`. `AgentPack` (`nat20-seat-contract::pack`) holds the files, each agent's pieces, model, effort, tools and the settlements its wakes end on, under four version axes, and `GET /table/{id}/pack/{pack}` serves it. The table's own runtime reads the same pack. What a call settles as stays the table's word in each result, so the pack has no settlement rule per tool.

Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 3, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-96.
