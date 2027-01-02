---
type: Milestone
title: "Summons («Призыв»)"
description: "Creatures and objects a spell, an item or a class feature calls to the table and someone directs, the SRD tier 1 slice for summoning (KR B9); no number until Stas gives one"
state: open
---

# Goal

A called creature takes its turns under the engine and answers to whoever called it: Find Familiar, Find Steed, Spiritual Weapon, Flaming Sphere, the druid's Wild Companion, and the items that call. Count of 2026-12-11 (<https://claude.ai/artifact/2wPSW5KQkWmdSDGCZH9jc5>): the rule touches 13 missing items, 7 spells, 4 magic items, 1 class feature and 1 monster.

- **Its own design with a table side:** who directs the summon at the seat, and what the page shows.
- Spiritual Weapon is ENG-66 of The Godmother (Stas, 2026-12-12 17:53Z: an effect with a position). It is built once, by this box, and the row stays in `tasks/the-godmother/`.
- **Things that wait for this box** (`held` in core's item seeds; the A5E ones are ITM-15): the Bag of Tricks, the Elemental Gem, the Silver Raven, the Pipes of the Sewers, the Staff of the Python; seven A5E items (four True Names, the Archaic Creed, Death's Essence Pendant, the Faerie Love Letter). The saddle and the barding wait for riding, `held` there as "mounts".
- **From New trades:** the Druid's Wild Companion and the Warlock's Pact of the Chain.
- **Gives to other boxes:** the kit for a creature that enters and leaves a running fight, to the long tail's Split (ENG-114); the effect with a place, to Wings' lasting areas.
- **Hands on:** the Octopus as a familiar and Shark Telepathy to Water; flight above the ground and the Contract of Indentured Service's specter to Wings; who in Wend calls what to MAP-77.
- Was called «Чужая воля»; forced action moved to the Godmother (Stas, 2026-12-11).

Scope `docs/scope/summons-scope.md`, design `docs/design/summons-design.md`, decision 0183: accepted 2027-01-02 (Stas, 10:27Z: «Да согласен», yes to the five questions of design §16 as recommended). A creature follows its caller's standing order; flyers land before Wings by rule V1; riding is here and last; a talking familiar obeys every order and has a voice; the small rules (a) to (f) stand.

# Exit criterion

The design, §15, which refines the scope's §5, each row naming its lowest layer (decision 0080):

| Layer | Rows | Task |
|---|---|---|
| Core test, no model | 1 every entry has its account, and no seed line names Summons; 2 every rule has its test | ENG-121, ENG-66, ENG-122, ENG-123, MON-31, MON-32, ITM-22, ITM-23 |
| Conformance fixture, no model | 3 a familiar and a thing; the bag; the steed | API-139; API-140; API-141 |
| Table test, no model | 4 T1 to T3 and the leak scan; 6 a familiar crosses a scene, a night and a save | API-139, API-141 for the rider |
| Seeded fight, no model | 5 no wake is added | AGT-228 with a familiar, API-140 with a bag's creature |
| App snapshot tests, then a person | 7 the screens match the canvas | CON-165, CON-166 |
| A person (Vera) | 8 the lines as merged | AGT-228, API-141 for the horse |
| A live run smaller than an exit run | 9 the scene, all AI, at level 3 | AGT-229 |
| The same, then a person | 10 sixteen typed phrases, and Stas reads the count | AGT-229, API-141 for the horse's phrase |

No exit pair, no full game and no hours of Stas at the table. Recommended, not a row: he plays one scene with a familiar of his own.

# Tasks

15 rows for the design's 15 PRs: 14 here and ENG-66. They are 18 PRs, since each of the three pins is a PR of its own inside the contract row it feeds (Rule 5). Merged: 0.

1. Core, first: ENG-121 the kit. Everything here waits on it, and so does the long tail's ENG-114.
2. Core, side by side after it: ENG-66 things with a place, ENG-122 familiars, ENG-123 riding (last in priority; nothing in core waits on it).
3. Core, one after another from ENG-122: MON-31 flyers; then MON-32 the Chain's forms beside ITM-22 the items (with ENG-118, the long tail's roll on a table); then ITM-23 the gem, A5E and the leftover clauses.
4. Table: API-139 (first pin: ENG-121, ENG-66, ENG-122), then AGT-228 the lines and the agents, then API-140 (second pin: MON-31, MON-32, ITM-22, ITM-23).
5. App: CON-165, after API-139 and the drawn screens.
6. Live: AGT-229, after AGT-228 and API-140.
7. Riding, last: API-141 (third pin: ENG-123), then CON-166.

Critical path: ENG-121, ENG-122, MON-31, ITM-22, ITM-23, API-140, AGT-229. To the first owl at the table it is shorter: ENG-121, ENG-122 and ENG-66, API-139, AGT-228. One pin PR is open at a time across this box and the long tail (scope §7).

Stas owes two things: one look at the drawn screens (CON-165, with the rider's in the same sitting) and the count of the typed phrases (AGT-229).

# Status

open, no number. Scope, design and decision 0183 accepted and the rows filed 2027-01-02; 0 of 15 done. First of the rule-bound boxes, with the long tail (Stas, 2027-01-02 00:26 in Jerusalem). Opened 2026-12-11 at Stas's ask («Давай каждый из этих слайсов найдет свой домик в roadmap - новый или уже существующий milestone»; names approved: «Названия новых коробок - Ок»). Place in the order: `docs/roadmap.md`, section "SRD tier 1".
