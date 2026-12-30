---
type: Task
id: MON-26
title: "A scripted archer with no line of fire walks to a spot it can shoot from"
pri: P1
dest: Ours
size: S
state: todo
area: "3. Monsters (E2, E3)"
---

Found by MAP-64 in the Russian all-AI Mill run the_silent_mill-2026-12-19T08-50-19-115Z (nat20-runs ba14f28), last yard fight, and reproduced by replaying its engine log. From round 6 to round 22 four unhurt goblins ended every turn without moving while Bren stood alone in front of them. Their bows had no line of sight (a dead wolf in the way, ENG-73), and the adapter's scripted turn (`choose_attack` in `crates/nat20-api-server/src/adapter/game.rs`) tries only melee in reach, a ranged attack from where the goblin stands, and melee after a move that reaches in one turn. Bren was 49 feet away, beyond one move, so nothing was usable and the goblin ended its turn.

Even with ENG-73 fixed, a live creature in the way or a wall gives the same stall.

MON-29 built the other half: a foe with no attack in reach or range walks toward its nearest target, with a Dash when that brings it closer. So the goblins above would close in now instead of standing still, and what is left is the bow: they walk up to a sword when a few steps aside would clear the shot.

Done:
1. A scripted foe with a ranged attack and no line of fire from where it stands moves to a spot within this turn's walk that has one, and shoots; only when there is none does it walk toward its nearest target.
2. An adapter test with no model: a goblin with a body between it and its target steps aside and shoots in the same turn.

## Status

todo. Traced 2026-12-19 in thread "Fix the Mill scene loop" (MAP-64 item 3). Cut to the ranged half 2026-12-30 by MON-29.
