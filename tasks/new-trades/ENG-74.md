---
type: Task
id: ENG-74
title: "Paladin, levels 1 and 2: the class, Lay On Hands, a Fighting Style and Divine Smite"
pri: P2
dest: Fork
size: M
state: done
---

Core has no Paladin, and Kit (`docs/design/trickster-paladin-design.md`, decision 0151) plays the Mill at level 2. Stas took these two levels ahead of the rest of New trades (`/lgtm` on table #885, 2026-12-23).

From SRD 5.2.1: d10, Wisdom and Charisma saves, all armor and martial weapons, half-caster slots on Charisma from level 1, prepared spells from the Paladin list core already holds; Lay On Hands (a pool of 5 times the level, a Bonus Action, 5 points end Poisoned); a Fighting Style at 2; Paladin's Smite (Divine Smite always prepared, and one cast a Long Rest without a slot). Weapon Mastery stays out, as for the Fighter.

Check: a level 2 Paladin stands with the SRD's numbers; Lay On Hands heals, runs out and comes back on a Long Rest; Divine Smite adds its Radiant dice after a melee hit, free once and then with a slot: tests in `core/tests/`, no model. `docs/PROGRESS.md` gets its rows.

## Status

done 2026-12-23: core #178, the SRD's numbers, Lay On Hands and Divine Smite are tested in `core/tests/class_paladin.rs`. Lay On Hands restores 1, 5 or as much as the target needs, not any amount. Not built: Blessed Warrior and Weapon Mastery. The same PR fixed two upstream bugs: half casters' slots rounded down, and a level 1 character's Hit Points left out Constitution.
