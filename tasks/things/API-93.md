---
type: Task
id: API-93
title: "Tool checks at the table"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done (design PR 19, Rule 1): `check.tool` on `request_check`, `Sheet.tools`, the fixture. Lowest layer: fixture replay.

## Status

done 2026-12-25 (contract 1.0.0-dev.93, protocol §4.3, fixture `tool_checks.jsonl`). The engine rolls the tool's own ability whatever the skill's is, as SRD 5.2.1's tools say, and refuses a tool on a saving throw. The Narrator's `request_check` takes `tool`. Left for the table's own rows: the tool's trained or untrained line on the bag (CON-116, CON-117). Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
