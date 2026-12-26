# 0163. Each of the nine tier 1 quests has its own place on the map

- **Status:** Accepted, 2026-12-25
- **Date:** 2026-12-25
- **Decided by:** Stas (card, 2026-12-25 22:42Z, «Да, место каждому квесту»; thread reply 23:26Z on the Dyke, «Договорилсь»)

## Context

Decision 0155 placed tier 1 as a mix with one coast quest at the map's free slot, `wendmouth_spare` on the salt flats, and the scope allowed no new map places. On 2026-12-24 that quest became nine («Малая вода», «Жёлтый флаг», «Полный пансион», «Плясуны», «Пещеры дракона», «От заката», «Дамба», «Ягнятопад», «Костры»). The map has one free slot and refuses two places with one slot, so eight quests could not open. «Камень A» (`docs/design/kamen-a-system-design.md` §5) already fills `wendmouth_spare` with its own pack and names the Dyke as a place of its own.

## Options

### A. A place for each quest; `wendmouth_spare` stays with «Камень A»
- Pro: each quest is somewhere the party can be sent to, see on the way and come back to.
- Pro: «Камень A» can return with its place untouched.
- Con: nine new places and their roads, each a drawing on the map.
- Con: places past Saltmouth cross water, which the engine does not model; the lighter stands as a road with its own scene zone.

### B. One coast quest at `wendmouth_spare` that holds the rest as scenes (0155 as written)
- Pro: no new places.
- Con: far over the cap of 6 to 10 creature kinds for a site quest; two of the nine are in the hills, not on the coast.

### C. «Дамба» takes `wendmouth_spare`, eight new places
- Pro: one place fewer.
- Con: the slot is taken twice, by «Дамба» and by «Камень A».

## Decision

A. It replaces the coast quest in decision 0155's vehicle A. The rest of 0155 (the mix, the counting rule, no additions to the exit-run packs) stands.

## Consequences

- Nine places in nat20-studio (MAP-87), as the scope's §2.3 table lists them. Bald Hill stays undiscovered until the Godmother.
- Six open once the party has stood in Saltmouth, three from the Highsteads. They are played between contracts, not as detours inside one.
- What the harbourmaster learns in «Жёлтый флаг» or «Малая вода», the other reads: they share Cork Island.
- The scope's §3 line "no new map places" is struck.

## Revisit when

- A quest is cut: its place goes with it, unless another scene stands there.
- The engine learns to travel by water.

## Sources

Zoya's place page and her answer to the editor's review, `srd-coverage/tier1-in-the-world/zoya-places-2026-12-26.md` and `zoya-on-the-review-2026-12-26.md` (project's shared files).
