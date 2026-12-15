---
type: Task
id: CON-99
title: "Phone latency, measured"
pri: P1
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §8: on a phone on a mobile network, three numbers measured separately per agent turn: time to first visible text, committed narration (settled) and full completion, with p95 reported against the scope's 10 s AI turn and 6 s narration; if narration misses 6 s, the fixes in §8's order are tried and reported.

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md` §9 step 5, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-98.
