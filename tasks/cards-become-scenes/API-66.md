---
type: Task
id: API-66
title: "A roster person the Narrator places stands as the roster holds them"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Found by Copilot on table #603 (API-65) and left open there. A place's roster people arrive in its scene by themselves (API-48): the engine stands each with the monster, Hit Points and goods the world holds, marks them met, and writes back how they leave. A person the Narrator places with `place_creature{npc}` gets none of that: the creature is the list entry's, fresh, and the world neither marks the person met nor learns how they left. Marking them met alone would write a fresh creature's Hit Points over the roster's.

Done means:
- `place_creature` with the `npc` of a living roster person of the campaign's world stands that person as the roster holds them (monster, Hit Points, goods, name), marks them met, and the world writes back how they leave, as for one who arrived by API-48. Protocol §4.10 says so; a fixture shows it.
- A person who already stands in the scene is refused a second placement by the engine too (the table already places nothing for one, and its opening guard counts them as standing: MAP-45).

Check: a fixture on the test world: a wounded roster person placed by the Narrator stands with the roster's Hit Points, is among the known people after, and leaves with what the scene did to them: test, no model.

Waits on: API-65. It gates the conversion of any scene at a place with roster people (MAP-42 on).

## Status

Not started.

Written 2026-12-04 from Copilot's fourth finding on table #603. No price yet: Yan's next sweep prices it.
