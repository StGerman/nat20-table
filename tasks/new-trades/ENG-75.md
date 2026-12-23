---
type: Task
id: ENG-75
title: "Magic Initiate casts its level 1 spell with slots too, and a Human may take it"
pri: P2
dest: Fork
size: S
state: done
---

Three gaps found for Kit's build (`docs/design/trickster-paladin-design.md` §6):

- the feat's level 1 spell works only through its one free cast a Long Rest. SRD 5.2.1: "You can also cast the spell using any spell slots you have." Kit's Healing Word needs it;
- the Human's *Versatile* offers only Savage Attacker and Skilled, so nobody can pick a Magic Initiate there;
- the Wizard feat's list lacks Minor Illusion, which core has, and Unseen Servant, which core lacks.

Check: a character with the Cleric feat casts Healing Word free, then again with a slot, and can't once both are gone; a Human picks the Wizard feat with Prestidigitation, Minor Illusion and Unseen Servant: tests in `core/tests/`, no model.

## Status

done 2026-12-23: core #179, tested in `core/tests/origin_feats.rs`. Versatile now offers every SRD Origin feat, and a background whose feat is already taken is refused. Unseen Servant is narrated, not a creature on the map.
