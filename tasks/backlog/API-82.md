---
type: Task
id: API-82
title: "A healer may heal themselves: spells that may take the caster as a target"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

`legal_actions` lists the actor among an option's targets only for a carried item and the actions named in `ON_SELF_TOO` (`adapter/game.rs`), so nobody can cast Cure Wounds, Healing Word, Bless or Guidance on themselves, though SRD 5.2.1 lets them and core allows it. Found with Kit (CHR-19), and as true of the Cleric.

List the caster for each spell whose text allows it, never for one that harms; the choice of spells is data of the spell, not of its name, if core's targeting can tell. The seat's choices and the AI players' tools then need the caster's own line to read well ("yourself").

Check: a conformance fixture where a hurt Cleric casts Cure Wounds and Healing Word on themselves; no attack option lists its own actor.

## Status

todo.
