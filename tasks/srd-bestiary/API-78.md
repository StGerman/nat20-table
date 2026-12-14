---
type: Task
id: API-78
title: "Pin core after the third kit, T3's floor at the new count"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

The table pins core after ENG-68's parts merge, and T3's floor (`adapter/monster.rs`) rises from API-71's 104 to the blocks that loaded. Pins may land in steps while the kit is built; the last one closes the row.

Done: `nat20_core` pinned to `master` after ENG-68's last PR; T3 loads every landed block and its floor equals the count; any new core event the adapter meets maps to a wire event or is logged on purpose; the full table suite green.

Lowest layer (decision 0080): a test with no model; exit rows 2 and 3.

## Status

todo. Filed 2026-12-14 with ENG-68. Waits on: ENG-68.
