---
type: Task
id: MON-26
title: "A scripted foe that can't attack from where it stands moves to where it can"
pri: P1
dest: Ours
size: S
state: todo
area: "3. Monsters (E2, E3)"
---

Found by MAP-64 in the Russian all-AI Mill run the_silent_mill-2026-12-19T08-50-19-115Z (nat20-runs ba14f28), last yard fight, and reproduced by replaying its engine log. From round 6 to round 22 four unhurt goblins ended every turn without moving while Bren stood alone in front of them. Their bows had no line of sight (a dead wolf in the way, ENG-73), and the adapter's scripted turn (`choose_attack` in `crates/nat20-api-server/src/adapter/game.rs`) tries only melee in reach, a ranged attack from where the goblin stands, and melee after a move that reaches in one turn. Bren was 49 feet away, beyond one move, so nothing was usable and the goblin ended its turn.

Even with ENG-73 fixed, a live creature in the way or a wall gives the same stall.

Done:
1. A scripted foe that has no attack from where it stands takes a ranged attack after moving to a spot it can shoot from, or else moves toward its nearest target; it ends its turn standing still only when no move helps.
2. An adapter test with no model: a goblin with no shot and no reach this turn moves, and shoots or closes in on the next.

## Status

todo. Traced 2026-12-19 in thread "Fix the Mill scene loop" (MAP-64 item 3).
