---
type: Task
id: CON-97
title: "Prompt packs the phone downloads"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §6: the prompt files, briefing templates, tool definitions and each tool's settlement rule in a pack versioned on four axes (template language, variables, tool schemas, result types), served at `GET /table/{id}/pack/{version}`; the Narrator's prompt that `dm.rs` builds today moves into templates with typed variables; a table opens only on a pack the app supports and keeps that pack for its life; a change inside a supported version ships with the next merge.

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 3, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-96.
