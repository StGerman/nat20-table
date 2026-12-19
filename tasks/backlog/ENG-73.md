---
type: Task
id: ENG-73
title: "A body in the way swallows an arrow that hit: no damage, and the archer stops for the fight"
pri: P1
dest: Fork
size: M
state: todo
area: "2. Engine correctness (core)"
---

Found by MAP-64 in the Russian all-AI Mill run the_silent_mill-2026-12-19T08-50-19-115Z (nat20-runs ba14f28; engine da00240), last yard fight, and reproduced by replaying its engine log. Twice goblin_3's Shortbow attack on Ilsa rolled a hit (r1317, r1363) and its damage (r1318, r1364), and no damage landed: after the rolls core logged `Failed to instantiate projectile for action instance …: NoLineOfSight` (`components/actions/execution.rs`), and the turn ended. The Narrator told the wounds; Ilsa's Hit Points did not move.

In the same fight a dead wolf (wolf_1) lying beside Bren stood between him and all four goblins: the line-of-sight raycast for their bows (a parabola) hit the corpse, so from round 6 to round 22 none of them could shoot (see MON-26 for why they then stood still).

Under SRD 5.2.1 a creature in the way gives the target Half Cover at most; it never blocks line of sight, and a dead creature is an object, not a wall.

Done:
1. A creature in the line of fire, standing or fallen, never stops a ranged attack: at most it gives cover, as the rules say.
2. A projectile that cannot be made never leaves a rolled hit without its damage: the attack is refused before the roll, or its damage lands.
3. A core test with no model: a goblin shoots a target with a fallen wolf between them, and the damage lands.

## Status

todo. Traced 2026-12-19 in thread "Fix the Mill scene loop" (MAP-64 item 3).
