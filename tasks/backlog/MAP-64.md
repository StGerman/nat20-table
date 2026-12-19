---
type: Task
id: MAP-64
title: "The Mill never loads a scene it already played: the storeroom loop, its yard door and the idle goblins"
pri: P0
dest: Ours
size: M
state: done
area: "7. Maps and scenario (E7)"
---

Found in the Russian all-AI Mill run the_silent_mill-2026-12-19T08-50-19-115Z on 6a42d345 (nat20-runs ba14f28; CON-82). The party took the back door: cellar, yard, then the storeroom. The storeroom's only exit (`s4_captured_goblin` → `s5_mill_cellar`) loaded the cellar again from scratch: Gritch and the wolves alive, Wenna tied again; then the yard came back the same way and the party fell there. The AI players said so ("We already freed Wenna") and nothing answered it. Vera, reading six scenes, would have closed the laptop at the second yard: "I spent an hour freeing the girl, and they tied her back up."

Done:
1. No scene loads twice with its fight and people reset: a scene the party has played either is not an exit any more, or loads as it was left (a skeleton fix in nat20-studio, a table rule, or both: the fix decides, with a test with no model that walks the back-door route).
2. The storeroom's door to the yard is a way out the Narrator can take; in that run the party tried the open door for about three minutes and was refused.
3. Found in the same run, causes not traced: four unhurt goblins stood still for 17 rounds of the last fight with Bren in front of them; two hits on Ilsa rolled damage but took no Hit Points while the Narrator told the wounds. Each is traced to its cause and fixed, or gets its own task.
4. One all-AI Mill run that takes the back door plays to scene 6 with no scene loaded twice and passes the audit.

## Status

done 2026-12-19. Items 1 to 3 built in thread "Fix the Mill scene loop" (table #869, nat20-studio #6). Item 4 dropped by Stas on 2026-12-19: MAP-64 closes on the tests with no model. The one live run for it, the_silent_mill-2026-12-19T13-20-56-674Z on 13141cc (kept on Stas's Mac, not uploaded), stopped at the ChatGPT plan limit in scene 3; scenes 1 to 3 each loaded once, audit 113 of 113 rolls cited, leak scan clean; the party failed the shove at the cellar door and went round by the yard, so the back door was not taken.

1. Both. The table refuses to load a scene this run played already (`DmTools::load_scene`, reason `played_scene`, one retry), and `pack load` names any scene where a route through the skeleton is stuck because every exit leads to a played scene (`route_problems`; test `a_route_that_comes_back_to_a_played_scene_is_stuck`, no model, walks the back door and names the old storeroom). nat20-studio #6: the yard leads into the storeroom before the cellar only, and after the cellar the storeroom's door leads home to `s6_wrap_up` (Zoya's read in it).
2. The storeroom door to the yard: stepping out and back is told in the scene; after the cellar it is the way home. The Narrator's refusals in the run were `move` calls to anchors the storeroom does not have (`yard_gate`, `mill_door`), with no exit to take.
3. Traced by replaying the run's engine log: the hits on Ilsa rolled damage and then the arrow found no line of sight past a body (core's `NoLineOfSight`), so none landed: ENG-73. The idle goblins had no shot past a dead wolf at Bren's feet and their scripted turn never moves to one: MON-26 (and ENG-73).
