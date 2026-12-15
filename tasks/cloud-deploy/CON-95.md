---
type: Task
id: CON-95
title: "The operation journal and the resume test with no model"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §3: on the server, every tool call keyed by `(table, wake_id, op_id)` with its argument digest, status, result and the revision it produced; the same key with the same digest returns the stored result without running again, other arguments under the same key are refused, a running call is awaited; a wake with no checkpoint on the device ends as interrupted with its committed effects kept, and the agent is woken with a `SceneReset`. The gate test, with a scripted Narrator and no model: a tool commits, the connection drops right after, the turn resumes on another device, and the world shows exactly one change.

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md` §3 and §9 step 2, decision 0140 (accepted by Stas, 2026-12-14). It gates CON-96 to CON-99. Builds on CON-94.
