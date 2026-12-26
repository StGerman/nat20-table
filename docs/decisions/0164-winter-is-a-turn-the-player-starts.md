# 0164. Winter is a turn the player starts, and spring reads autumn's deeds directly

- **Status:** Proposed
- **Date:** 2026-12-26
- **Decided by:** Stas decides on the PR. He decided on 2026-12-26 that «Ягнятопад» plays in late spring and the game must learn to pass a winter («Работа это окей, мы тут как раз для этого»). Lev Neiman proposes option A; design `docs/design/nine-quests-arc-and-winter-design.md` §6.

## Context

Facts checked on main 5a662816 and nat20-studio 09b1b8a:

- The world's clock is a day number and a minute (`crates/nat20-world/src/clock.rs`). Nothing in the engine knows a season: "late autumn" is prose in *The Way Back* and lore.
- Between contracts the clock moves to the day after the saved day plus the trip (`Memory::carried`). No command moves it further.
- Hit Points are not kept between sessions; purses, Exhaustion and malnutrition are. A debt is a deed with no amount and no date (`fenn_gave_credit`, `owes_sedge_a_favour`). The engine holds no dated promise.
- *The Way Back*'s card `salt_on_credit` writes five deeds. Nothing in the studio reads them yet (`worlds/wend/deeds.md`); the Godmother's accepted design reads all five in its scene 7.
- A deed is read by `if` and `unless` only, never by its age (Milestone 11 design).
- Draws run only inside a contract, and a site session holds a memory and no deck (`SiteWorld`, `crates/nat20-api-server/src/campaign.rs`). Both contracts end before spring, so in spring nothing loads but a pack's own scenes (Zoya's board, 2026-12-26).
- The Godmother's accepted design gives a scene header `reads` (`if`, `unless`, the people placed) and `certain` scenes that load at an arrival (decision 0130, Proposed). The Mill, the Godmother and «Костры» speak of this autumn and this winter in their own text.

## Options

### A. A turn the player starts; spring text reads autumn's deeds through the scene reads we have (proposed)
The world keeps one season. Only the human's yes turns it, between contracts, at one of the places the map marks for wintering, with the list of what will not wait shown first. The turn moves the clock and writes one deed, where the party wintered. What a household did over winter is a read on its place scene, keyed by autumn's deeds with `if` and `unless`.
- Pro: one new fact in the world (the season) and one new deed; debts, purses and people are untouched, so nothing is lost unawares.
- Pro: no new block type: the Godmother's reads gain one optional field, `season`.
- Pro: the five salt deeds get a second reader with no new record.
- Con: a consequence that needs two deeds repeats the condition in each reader.
- Con: autumn has no deadline; nothing presses the player to turn.

### B. A turn, plus a winter table the engine resolves
Rows `if` deeds, write winter deeds, may move or kill a person.
- Pro: one place says what winter did; readers stay simple.
- Con: a second system in one milestone; every row is a new deed owed a reader; a death nobody saw is the loss the player did not choose.

### C. The clock runs through winter
The party rests or travels day by day until spring.
- Pro: no jump; the calendar is honest.
- Con: over a hundred nights with nothing to decide; purses cannot pay for them at SRD lifestyle prices.

### D. The Narrator tells the winter from the deed list
- Pro: no code.
- Con: a memory that lives in a prompt; no test can check what it said, and two scenes can disagree.

### E. The season belongs to the pack, not the world
A spring pack says "spring"; the world keeps no season.
- Pro: smallest: a label.
- Con: a party can play a spring pack and then an autumn one; the world is spring on Tuesday and autumn on Friday.

## Decision

Proposed: A. It is the smallest version that carries the spring coast and «Ягнятопад», and it keeps the record, not the model, as the memory. B's table is the first thing to add if the revisit signal fires.

## Consequences

- The world file gains `seasons`; the world's memory gains `season`; a pack's campaign block, a scene's gate and a read may name the seasons they hold in. Roster format stays 2.
- The map marks the wintering places: Wendford, the Highsteads and Saltmouth, the three whose households read the deed.
- One command, one event and one query cross the engine wire, all additive (design §9).
- Winter kills nobody and moves no coin.
- Every spring line that depends on autumn is hand-written, one read per deed or pair of deeds.
- *Fair in Wend*, *The Way Back*, the Mill, the Godmother and «Костры» name `late_autumn`; a party that has turned the season is not offered them. In spring the valley has no contract unless one is written (design §15 question 3).
- A `certain` scene must load with no contract, at the opening of a site session at its place (design §5 rule N6), or nothing stands in spring; decision 0130 gains that clause in the PR that builds it.
- The Narrator tells the household's winter and asks the player for the hero's own (design §6 rule W8).

## Revisit when

- The same pair of deeds is repeated as a condition in more than three spring readers: then B's table earns its place.
- A trace finds a player who never turned the season because nothing asked: then the world needs a visible date (design §15 question 1, option B).

## Sources

Design `docs/design/nine-quests-arc-and-winter-design.md`; the editor's review, Zoya's answer and her board of the first draft, 2026-12-26 (project files, `srd-coverage/tier1-in-the-world/`); `docs/design/the-godmother-system-design.md` §4 and §5.2; decisions 0063, 0077, 0130, 0155.
