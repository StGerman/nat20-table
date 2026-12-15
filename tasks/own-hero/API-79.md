---
type: Task
id: API-79
title: "Story XP: a quest's or scene's `on_end` awards XP, written by the engine (own hero, design §7 E1)"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

A scene's or quest's `on_end` can name story XP; the engine writes it with the deed as `xp_awarded`, reason `story`, and opens the level-up when it is due (design §6.3, §7 E1). The Narrator has no tool that sets XP (Rule 4). Rule 1 in one PR: contract, protocol §4.14, a fixture, CHANGELOG, `xtask gen`, then the engine and the table.

Done: exit row 2 (scope §4). Lowest layer: a test with no model (a contract fixture).

## Status

todo. Lane A, first. Waits on nothing. MAP-58 (the stops' story XP) waits on it. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.
