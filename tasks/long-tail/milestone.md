---
type: Milestone
title: "Long tail («Длинный хвост»)"
description: "The small SRD tier 1 rules no other box carries: worn gear, split, engulf, ethereal, size change, made things, two illusions (KR B9); a v1.0 gate since 2026-12-24; no number until Stas gives one"
state: open
---

# Goal

Each small rule that no other box carries works in the engine. Count of 2026-12-11 (<https://claude.ai/artifact/2wPSW5KQkWmdSDGCZH9jc5>):

- **Rules left** (checked in the fork 2027-01-02): worn gear, split, engulf, the Ethereal Plane, one size up or down, made things, a rolled table, two illusions, and seven clauses core left out. Metamagic, possession and most of swallowing are built already.
- **12 items land last with this box:** 6 monsters, 3 spells, 3 magic items. Ghost, Specter and Will-o'-Wisp, with incorporeal movement, went to Wings.
- **Climb and jump** went to Walls and cover (`tasks/walls-and-cover/`), with the 8 items that need only them (Stas, 2027-01-02).
- **Things that wait for this box** (`held` in core's item seeds; the A5E ones are ITM-15): the Deck of Illusions, the Potion of Growth, the Robe of Useful Items. The A5E ones held here come after v1.0 (Stas, 2027-01-02: «Да»).
- **From New trades** (`dropped` in core's `core/tests/data/classes/`): Enlarge/Reduce, Goodberry, Phantasmal Force; a Druid's change of a known form on a Long Rest, and gear dropped or worn in a form; a Monk's Dexterity for Grapple and Shove, and a deflected attack sent at someone other than the attacker; a Thief's spell from a magic item with Fast Hands.
- **Waits on** the first core PR of Summons, for Split only.

Scope `docs/scope/long-tail-scope.md`, design `docs/design/long-tail-design.md`, decision 0185: accepted 2027-01-02 on Stas's answers (A5E leftovers after v1.0; plain gear can be destroyed for good; a smith mends it, in v1). The smith has his own design (`docs/design/smith-design.md`, decision 0186, accepted the same day): he mends for coin, and sells plain weapons and armor.

# Exit criterion

The scope, §6, and the design, §11, each row naming its lowest layer (decision 0080):

| Layer | Rows | Task |
|---|---|---|
| Core test, no model | 1, 2 | ENG-113 to ENG-120, MON-30, ITM-21 |
| Conformance fixture, visibility scan | 3 (X1); 4 (X2) | API-134; API-135 |
| Seeded fights, no model | 5 (X4) | API-136 |
| Table test, no model | 6 | CON-162 |
| A person (Vera) | 7 | CON-162 |
| A live run smaller than an exit run | 8 (X3) | CON-162 |
| App test and screenshots | 9 | CON-163 |
| The smith's own rows (his design, §12) | K1, K2; K3 to K5; the shop | API-137; CON-164; API-138 |

No full game and no hours of Stas at the table.

# Tasks

15 rows for the design's 17 PRs: each pin (T1, T2) is a PR of its own inside the contract task it feeds. Four more for the smith's four PRs.

1. Core, side by side, waiting on nothing: ENG-113 worn gear, ENG-115 engulf, ENG-116 ethereal, ENG-117 size, ENG-118 the rolled table, ENG-119 Phantasmal Force, ENG-120 the seven clauses.
2. Core, after another: ITM-21 made things (ENG-118); ENG-114 split (the first core PR of Summons); MON-30 the Black Pudding (ENG-113, ENG-114).
3. Table: API-134 (first pin; worn gear, split, size), then API-135 (second pin; the cube, away, made things, the card).
4. Beside them: API-136 the seeded fights, from the first pin to the second; CON-162 the lines, the seat and the two short scenes, after API-134.
5. App: CON-163, after CON-162 and API-135.
6. The smith, after API-134: API-137 his forge and the mending, then CON-164 the tool and the lines, API-138 what he sells, and MAP-117 the man himself in the studio.

Critical path: Stas's word on the Summons design, its first core PR, ENG-114, API-134, API-135, CON-162's second scene and CON-163. One pin PR is open at a time across this box and Summons (scope §7).

# Status

open, no number. Scope, design and decision 0185 accepted and 15 rows filed 2027-01-02; the smith accepted and his 4 rows filed the same day. Folder made 2026-12-24: the whole SRD tier 1 gates v1.0, the items that need new engine rules included (Stas, 2026-12-24 07:22Z, on a card about the v1.0 scope: «Весь первый ярус SRD», against Claude's recommendation). Before that the box was a backlog row in `docs/roadmap.md`, section "SRD tier 1", with no files (2026-12-11). Place in the order: `docs/roadmap.md`, section "SRD tier 1".
