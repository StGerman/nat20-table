---
type: Task
id: API-78
title: "Pin core after the third kit, T3's floor at the new count"
pri: P1
dest: Ours
size: S
state: done
area: "1. API contract and server (E1 follow-ups)"
---

The table pins core after ENG-68's parts merge, and T3's floor (`adapter/monster.rs`) rises from API-71's 104 to the blocks that loaded. Pins may land in steps while the kit is built; the last one closes the row.

Done: `nat20_core` pinned to `master` after ENG-68's last PR; T3 loads every landed block and its floor equals the count; any new core event the adapter meets maps to a wire event or is logged on purpose; the full table suite green.

Lowest layer (decision 0080): a test with no model; exit rows 2 and 3.

## Status

done 2026-12-14: pin faca608 (fork `master` after ENG-68, core #143 to #155, since API-71's b995baf). T3's floor is 129: API-71's 104 and the 25 blocks ENG-68 landed, every one spawning. The new core pieces the adapter meets: `HitPointsLost` (core #149's infernal wound, #154's Sea Hag drop to 0) moves the HP tracker to the engine's number and logs the owner's `hit_points`, since the wire has no damage-free loss event; a fall it causes is core's own `LifeStateChanged`. Every creature's new default actions: `thrown_attack` (core #145) is offered as "Thrown Attack (<weapon>)" when a Thrown melee weapon is wielded; `stanch_infernal_wound`, `extinguish_burning` and `attack_web` (core #149, #150, #153) are offered only when a creature has the wound, the fire or the web, the first and last on the actor too, and are never listed as unavailable. A self-targeted option is now offered only when core validates it on the actor. Monsters still act by their stat block's actions (T1) and `melee_attack` and `ranged_attack`. The contract, the fixtures and the seat goldens are unchanged; adapter test `an_infernal_wound_and_a_fire_are_tended_and_the_loss_is_logged`.

Was todo. Filed 2026-12-14 with ENG-68. Waits on: ENG-68.
