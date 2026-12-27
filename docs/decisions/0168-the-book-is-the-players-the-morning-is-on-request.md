# 0168. The player fills the spellbook, and changes ready spells on request

- **Status:** Accepted
- **Date:** 2026-12-27
- **Decided by:** Stas (project thread, 2026-12-27; `docs/design/spellbook-design.md` §9)

## Context

Core's Wizard holds in her book only the spells she prepares, so Ritual Adept is almost never seen and Evocation Savant (CHR-31, SRD tier 1) has nothing to add to. No class can change its prepared spells after a Long Rest, which SRD 5.2.1 gives to five of the twelve.

## Options

### A. The player picks the book's spells at each level; the morning's change is on request
- Pro: the rules as written; the book is the Wizard's own; no dawn stops for a question nobody raised.
- Con: one more question at a Wizard's level, two for an Evoker at level 3; a player may never notice the morning's line.

### B. The table fills the book; the morning's change is on request
- Pro: no new question at a level.
- Con: the spells in the book are a surprise to the one who wrote it.

### C. The player picks; every dawn asks what to change
- Pro: nobody misses it.
- Con: a question for up to five trades after every night on the road, most often answered "keep them all".

### D. Drop Evocation Savant and the morning's change with a note
- Pro: no work.
- Con: both are SRD tier 1, and all of it gates v1.0 (Stas, 2026-12-24).

## Decision

A.

## Consequences

Six PRs (design §6), one new command in the contract. Copying a found spell into the book is postponed to its own milestone after v1.0, `tasks/spells-from-scrolls/` (Stas, 2026-12-27). Tasks CHR-31, CHR-34, ENG-101, API-110, API-111.

## Revisit when

A road run shows that nobody, human or AI, changed a spell on any morning; or a Wizard's level is where players stop reading.

## Sources

SRD 5.2.1, Classes (Wizard, Cleric, Druid, Paladin, Ranger); `docs/design/spellbook-design.md`; tasks CHR-23 and CHR-31.
