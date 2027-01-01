---
type: Task
id: MAP-74
title: "The New trades wave: a caster for each of the about 25 spells that shape a scene"
pri: P1
dest: Ours
size: M
state: partial
---

A spell on the clerk's list is met on a sheet, not in the valley.

Done: about 9 persons, three spells each at most, no web on the coast; the other spells count when the arrivals book offers a class that has them. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; then one small all-AI scene that meets the mechanic, a live run smaller than an exit run (row 5).

## Status

partial. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 9 (table #906). Waits on: DAT-14, MON-27, DAT-9 to DAT-11, API-88; the class lists on AGT-191, API-87 and API-89.

2026-12-26: the arrivals book's new templates (API-87, `content.lock` 0a744936) put 18 of these spells on a trade's list, so their `waits_on` cells are cleared. 8 spells still wait on this task.

2027-01-01: New trades and MON-27 are done. Gwyn (Sleep) and Magda at Saltmouth's gate (Charm Person, Silent Image, Invisibility) stand in Wend, and their four `waits_on` cells are cleared. Since the same day core has Sanctuary and Dissonant Whispers, which a hero's trade may choose, so their cells are cleared too, and Dryad, Priest and Priest Acolyte (DAT-15). Ursula (Priest) at Saltmouth's quay, Lukas (Priest Acolyte, Sanctuary) at Wendford, Mona (Dryad) at the halt and Simon (Dissonant Whispers) at Saltmouth's gate stand in Wend, and the three cells are cleared. Nobody has played a scene with any of the six yet (row 5). What is left waits on core: Spiritual Weapon on ENG-66; Web on the wave that brings it (Wings, by the recount).

2026-12-26: Dryad, Priest and Priest Acolyte moved here from MAP-70.
