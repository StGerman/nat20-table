---
type: Task
id: API-82
title: "A healer may heal themselves: spells that may take the caster as a target"
pri: P1
dest: Ours
size: S
state: done
area: "1. API contract and server (E1 follow-ups)"
---

`legal_actions` lists the actor among an option's targets only for a carried item and the actions named in `ON_SELF_TOO` (`adapter/game.rs`), so nobody can cast Cure Wounds, Healing Word, Bless or Guidance on themselves, though SRD 5.2.1 lets them and core allows it. Found with Kit (CHR-19), and as true of the Cleric.

List the caster for each spell whose text allows it, never for one that harms; the choice of spells is data of the spell, not of its name, if core's targeting can tell. The seat's choices and the AI players' tools then need the caster's own line to read well ("yourself").

Check: a conformance fixture where a hurt Cleric casts Cure Wounds and Healing Word on themselves; no attack option lists its own actor.

## Status

done, 2026-12-26. Core's data tells: `only_helps` (`adapter/game/on_self.rs`) takes a spell none of whose variants has an attack roll, a saving throw, damage or an effect of kind `debuff`, and core's own target rules then refuse the caster where the text says "another creature" (Warding Bond). A scroll or a wand of an attack spell no longer lists its wielder either. At the seat such a spell is one line that opens on the caster, then friends, then foes, and its line for several targets takes no foe; an AI player reads `maren (yourself)`. Fixture `heal_yourself.jsonl`; a test names 20 spells that may take their caster and 17 that never may.
