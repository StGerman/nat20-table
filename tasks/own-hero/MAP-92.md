---
type: Task
id: MAP-92
title: "The pack format's additions are written down (nat20-studio; own hero, prologue party PR 4)"
pri: P1
dest: Ours
size: XS
state: todo
area: "7. Maps and scenario (E7)"
---

`docs/design/prologue-party-and-handoff-design.md` §5 "Pack format", in nat20-studio (`studio:` PR): `scenarios/README.md` and `scenarios/adventure.schema.json` say `company`, `closes`, `npcs[].role`, `then` and the two card sections a route, as CON-153 reads them. The format change lands in nat20-table first, then here.

Done: both files name every new field, and every pack still loads. Lowest layer: a test with no model (nat20-studio's CI runs `pack load`).

## Status

todo. Lane D, after CON-153. MAP-58 follows it. Written 2026-12-30 (Yan) from the accepted design, PR 4 of its §8 (decision 0169; Stas's cards of 2026-12-28, recorded in table #1117).
