---
type: Task
id: MAP-64
title: "The Mill never loads a scene it already played: the storeroom loop, its yard door and the idle goblins"
pri: P0
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Found in the Russian all-AI Mill run the_silent_mill-2026-12-19T08-50-19-115Z on 6a42d345 (nat20-runs ba14f28; CON-82). The party took the back door: cellar, yard, then the storeroom. The storeroom's only exit (`s4_captured_goblin` → `s5_mill_cellar`) loaded the cellar again from scratch: Gritch and the wolves alive, Wenna tied again; then the yard came back the same way and the party fell there. The AI players said so ("We already freed Wenna") and nothing answered it. Vera, reading six scenes, would have closed the laptop at the second yard: "I spent an hour freeing the girl, and they tied her back up."

Done:
1. No scene loads twice with its fight and people reset: a scene the party has played either is not an exit any more, or loads as it was left (a skeleton fix in nat20-studio, a table rule, or both: the fix decides, with a test with no model that walks the back-door route).
2. The storeroom's door to the yard is a way out the Narrator can take; in that run the party tried the open door for about three minutes and was refused.
3. Found in the same run, causes not traced: four unhurt goblins stood still for 17 rounds of the last fight with Bren in front of them; two hits on Ilsa rolled damage but took no Hit Points while the Narrator told the wounds. Each is traced to its cause and fixed, or gets its own task.
4. One all-AI Mill run that takes the back door plays to scene 6 with no scene loaded twice and passes the audit.

## Status

todo. Written 2026-12-19 on Stas's card in thread "Restore Russian language support": fix it now, in its own thread.
