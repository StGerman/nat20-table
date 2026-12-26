# 0164. v1 stays in late autumn; a winter to pass waits for v2

- **Status:** Accepted
- **Date:** 2026-12-26
- **Decided by:** Stas (thread "Plan the tier 1 content pack", 2026-12-26 08:33Z): «Я вообще не уверен что мы хотим сейчас влезать в смену сезонов. Как мы можем запарковать этот вопрос до v2?» It replaces his «Работа это окей» of 2026-12-25 on playing «Ягнятопад» in late spring.

## Context

Two pieces of the nine tier 1 quests were set in spring: «Ягнятопад» at the shearing, and a second visit to the coast. Nothing in the engine knows a season: the clock is a day number and a minute, and "late autumn" is prose in the packs and lore. A design for passing a winter (Lev Neiman, read by Zoya and Vera) came to seven table PRs, a command, an event and a query on the wire, a season on five packs, and hand-written spring text for every household.

## Options

### A. v1 stays in late autumn (chosen)
«Ягнятопад» moves to the autumn count, when some of the flock has gone back up to the high pasture. The coast is revisited the same autumn.
- Pro: no code, no wire, no season marks on packs.
- Pro: the Mill, the Godmother and «Костры» speak of this autumn and this winter already, and stay true.
- Con: nobody sees what a winter did to a household whose salt the party paid for.
- Con: Yetta's accepted text loses the shearing.

### B. Winter as a turn the player starts
Only the human's yes turns the season, after a list of what will not wait; spring text reads autumn's deeds.
- Pro: the strongest consequence the valley can show.
- Con: the cost above, for one quest and one return visit.

### C. A season as a label on the pack
- Pro: almost free.
- Con: the world is spring in one pack and autumn in the next.

## Decision

A. One quest and one return visit do not pay for a season, and both play in autumn.

## Consequences

- «Ягнятопад» (MAP-81) no longer waits on a winter design.
- Every piece written for v1 is set in late autumn. A promise "for the spring" may be said, and nothing pays it off in v1.
- There is no task row for winter. The design B rests on is kept whole for v2: table commit 136a5999, `docs/design/nine-quests-arc-and-winter-design.md`, and a copy in the project's shared files, `srd-coverage/tier1-in-the-world/winter-design-parked-for-v2-2026-12-26.md`. Vera would get through its winter offer alone, on the second draft.

## Revisit when

v2 is scoped.

## Sources

`docs/design/nine-quests-arc-design.md`; the tier 1 scope's rounds 6 and 7; Zoya's board and Vera's read of 2026-12-26 (shared files, `srd-coverage/tier1-in-the-world/`).
