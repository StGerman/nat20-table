---
type: Task
id: ENG-70
title: "Undead Fortitude's save waits for reactions"
pri: P2
dest: Fork
size: S
state: todo
area: "2. Engine correctness (core)"
---

Undead Fortitude's Constitution save runs inside the synchronous `systems::health::damage()`, so a reaction that changes a save (Indomitable, Bardic-style rerolls) cannot reach it before the zombie drops or holds at 1 Hit Point. Every other bestiary save now continues from `D20CheckResolved` (`systems::d20::check_then`, core #157). Done: the zero-Hit-Point and death handling in `damage()` becomes a continuation, with a forced-reroll test. No SRD reaction reaches a zombie's own save today.

## Status

todo. Filed 2026-12-14 from Codex's review of the SRD bestiary (/mnt/project-files/bestiary-codex-review.md, finding 3), deferred in core #157 as a design change rather than a fix.
