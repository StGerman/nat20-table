---
type: Task
id: ENG-71
title: "Escape picks which grapple to break"
pri: P2
dest: Fork
size: M
state: done
area: "2. Engine correctness (core)"
---

A creature held by two grapplers (possible since core #157) escapes from both with one check against the higher DC, because Escape targets the creature itself. Done: Escape targets a grappler or grapple instance, uses that grapple's DC and Disadvantage, and removes only its root and children; the table maps the new target. SRD 5.2.1, Grappled: the condition names its grappler, and each grapple has its own escape DC.

## Status

done 2026-12-18: core #160 (Escape targets the grappler: targeting default `grappler`, that grapple's escape DC and Disadvantage, and a success ends only its hold, with its root and children), pinned by this PR. The table lists the grapplers as the option's targets; Escape sent without a target goes to the one grappler when one holds the actor and is refused (`needs_target`) when two do; the seat keeps one line per way out when one holds the hero.

todo. Filed 2026-12-14 from Codex's review of the SRD bestiary (/mnt/project-files/bestiary-codex-review.md, finding 16), deferred in core #157 as a design change rather than a fix.
