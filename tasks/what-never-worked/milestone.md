---
type: Milestone
title: "What never worked at the table"
description: "Six things Stas's game of The Silent Mill showed were told and never done (fire, taking from the fallen, a deed before a fight, foes that stand still, experience after a truce, a captive's knot), and sparing a life; no number until Stas gives one"
state: open
---

# Goal

What the party sets alight, takes off a body, does before a fight or ties to a post is done by the engine and shown to the table. Foes that stood out of reach come for the party. A fight that ends in a truce or a rout pays for each foe by how it ended. The six are Stas's picks after his game of 2026-12-28; design `docs/design/what-never-worked-design.md`, decision 0174, both accepted 2026-12-29. The seventh, a foe knocked out when the hero says so, joined the same night (rules K1 to K7, decision 0177).

# Exit criterion

The design's §13, rows E1 to E20, as written there. By lowest layer (decision 0080):

| Layer | Rows | Task |
|---|---|---|
| Core test, no model | E1; E2; E3; E9 (tying, slipping); E17 | ENG-105; ENG-107; ENG-106; ENG-108; ENG-109 |
| Server test, no model | E5 | API-116 |
| Conformance fixture | E8; E9 (with the visibility scan), E11, E12 (`left_behind`); E4, E7; E18 | API-117; API-118; MON-29; API-119 |
| Table test, no model | E6, E10, E12 (the refusal), E13, E19 | AGT-210 |
| Live run of one scene, five times each | E14, the yard; E15, the storeroom; E20, a creature a hero means to stop | AGT-210; MAP-91; AGT-210 |
| A person | E16: Vera reads §7; Stas plays the Mill | AGT-210; the milestone's last step |

Stas plays last, on the build that passed E15, with E14 and E20 already passed. No exit pair.

# Tasks

15 rows (AGT-212 came out of the live rows, AGT-216 and ENG-110 out of Stas's game), 14 PRs planned (5 in the fork, 8 here, 1 in nat20-studio).

1. Core, side by side: ENG-105, ENG-106, ENG-107, ENG-108; then the pin, inside ENG-108. ENG-109 waits on nothing and joins that pin if it is ready.
2. API-116 and API-117 wait on nothing and run beside the core rows.
3. API-118, after the pin.
4. MON-29, after API-118. API-119, after ENG-109 is pinned.
5. AGT-210, after API-116, API-117, API-118, API-119 and MON-29.
6. MAP-91, after AGT-210: the studio PR, then the content lock.
7. Stas's game (E16).

API-116, API-117, API-118 and API-119 each move the contract version and the generated files: write them side by side, merge them one at a time.

The longest chain: ENG-108 and its pin, API-118, MON-29, AGT-210, MAP-91 and its lock, Stas's game.

# Cost

Stas: one Mill at the table (his game of 2026-12-13 took 52.8 minutes) and his `/lgtm` on the design PR. Fifteen live runs of one scene draw on the ChatGPT subscription. Actuals go to `docs/roadmap.md`, Delivery, at the exit.

# Status

open, no number. Opened 2026-12-29 with 10 rows; ENG-109 and API-119 joined the same night. Place in the order: `docs/roadmap.md`. The live rows E14, E15 and E20 passed on 2026-12-30; AGT-212 came out of them. AGT-216 and ENG-110 came out of his game of 2027-01-01. Open: Stas's game (E16).
