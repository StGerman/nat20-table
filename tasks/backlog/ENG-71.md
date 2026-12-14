---
type: Task
id: ENG-71
title: "Escape picks which grapple to break"
pri: P2
dest: Fork
size: M
state: todo
area: "2. Engine correctness (core)"
---

A creature held by two grapplers (possible since core #157) escapes from both with one check against the higher DC, because Escape targets the creature itself. Done: Escape targets a grappler or grapple instance, uses that grapple's DC and Disadvantage, and removes only its root and children; the table maps the new target. SRD 5.2.1, Grappled: the condition names its grappler, and each grapple has its own escape DC.

## Status

todo. Filed 2026-12-14 from Codex's review of the SRD bestiary (/mnt/project-files/bestiary-codex-review.md, finding 16), deferred in core #157 as a design change rather than a fix.
