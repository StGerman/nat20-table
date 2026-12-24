---
type: Task
id: CON-95
title: "The operation journal and the resume test with no model"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §3: on the server, every tool call keyed by `(table, wake_id, op_id)` with its argument digest, status, result and the revision it produced; the same key with the same digest returns the stored result without running again, other arguments under the same key are refused, a running call is awaited; a wake with no checkpoint on the device ends as interrupted with its committed effects kept, and the agent is woken with a `SceneReset`. The gate test, with a scripted Narrator and no model: a tool commits, the connection drops right after, the turn resumes on another device, and the world shows exactly one change.

## Status

partial, 2026-12-20: the journal is `crates/nat20-table/src/journal.rs` (`OpJournal`, one per table): calls keyed by wake and op with a sha256 digest of tool and arguments, the stored result and the engine's log head as the revision; the same call answers from the journal, other arguments are refused, a running call is awaited, a call runs to its end in its own task when the connection that sent it drops, and `interrupt` ends a wake with its committed calls kept. The gate test passes with no model: the Narrator's `drop_item` is cut mid-call on device A, device B resends it from A's checkpoint, and the yard holds one scimitar, the engine log one drop, the Narrator's memory its fact once. Left for CON-96: the `SceneReset` wake on the wire and the agent wire's calls going through the journal.

Written 2026-12-15 from `docs/design/agents-on-device-design.md` §3 and §9 step 2, decision 0140 (accepted by Stas, 2026-12-14). It gates CON-96 to CON-99. Builds on CON-94.
