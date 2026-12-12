---
type: Milestone
title: "Own hero and prologue"
description: "The human makes their own hero in the clerk's arrivals book and plays a short prologue before The Silent Mill, level 1 to 2, with level 3 at the Mill's end (design `docs/design/creation-and-prologue-design.md`, decisions 0119 and 0121); a v1.0 need; no number until Stas gives one"
state: open
---

# Goal

Design `docs/design/creation-and-prologue-design.md` §1: the player makes their own hero in a visit to a clerk who writes them into a book; the first hour teaches the game without a tutorial screen; a short prologue before *The Silent Mill* takes the hero from level 1 to level 2 and gathers the company, and the Mill's end brings level 3. Decisions 0119 (the hero and the prologue) and 0121 (the clerk builds the hero after the book closes), both Proposed in `docs/decisions/README.md`; the design and 0119 merged in table #648, 0121 in table #662, both on 2026-12-10.

Stas's priority 1 for v1.0 (2026-12-11 18:18Z, as `docs/roadmap.md` "Order now" quotes it).

# Exit criterion

The design's first cut: §7.1 "Exit rows, first cut", eleven rows, each naming its lowest layer (decision 0080). Read them there; they are not copied here, and they are the design's draft, not an agreed exit. Design §2 asks for a scope doc (`docs/scope/your-own-hero-scope.md`) with Stas's agreement before rows; it is not on main.

# Tasks

The hero's core half only, in the fork: CHR-13 (design §7 E3), CHR-14 (E4), CHR-15 (E5), ENG-54 (the core PR of E11) and ENG-55 (the narrated-spell shell). Written 2026-12-12 on Stas's go of 08:21Z (ask 1), ahead of the scope doc and of the design's acceptance: the design's header still reads "No task rows and no code until Stas accepts it", and his go covers these five rows only. The core work on them runs now (his «Оба паралельно» of 07:45Z); the design's other rows still wait for its acceptance. The other rows of design §7 (E1, E2, E6 to E10, E12 to E18, and E11's second PR, contract and engine) are written later, the table and app ones after the cutover, as `docs/roadmap.md` "Next" says.

# Status

open, no number. Folder made 2026-12-12 with the core half's rows, on Stas's answer in the thread "Plan the road to v1.0" (named "Map dependencies between milestones" until 2026-12-12), 08:21Z: «Ok for all recommendation», to six asks; ask 1 was whether to write the tasks for the hero's core half (species, Alert and Magic Initiate, vision, the spell shell), recommendation yes. These rows run in the fork in parallel with the SRD bestiary, beside the Rust table's cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно», quoted in `tasks/srd-bestiary/milestone.md`). Place in the order: `docs/roadmap.md`, "Order now". The Dragonborn ancestries core lacks are in no E row of the design and have no task here (`docs/roadmap.md`, "SRD tier 1"). The same table lists Invisible among this box's rules; the design names it in no E row, and it has no task here either. The Goliath's giant ancestries beyond the one CHR-13 needs are the same kind of gap if its core PR leaves them out.
