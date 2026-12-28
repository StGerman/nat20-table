---
type: Task
id: MAP-58
title: "The prologue's three stops as text scenes, from the outer quay to Wendford green (own hero, design §7 E9, part 1 of 3)"
pri: P1
dest: Ours
size: L
state: todo
area: "7. Maps and scenario (E7)"
---

Design §6.1 to §6.3 and §7 E9: three text scenes (decision 0115), about 20 minutes each: stop 1, the outer quay on Cork Island, the hero alone, the first roll told once in plain words, a small fight with Giant Rats (50 to 100 XP, all the hero's) and a written loss end; stop 2, Saltmouth, the first companion, the fare and the company's paper read aloud and marked; stop 3, the Halfway inn and the road told, `word_sent_ahead`, a check that fails and moves the story, a short rest, story XP to 300 and level 2. One opening paragraph per origin (twelve). The 40 miles are told, never a `travel` (the bridge card stays unspent). The limits of §6.1 hold.

Done: exit row 6. Lowest layer: a live run smaller than the exit run (`play:scene` on the three stops, ending at level 2, no `travel` on the bridge road). Zoya's board check and Vera's read of a stop sample quoted in the PR.

## Status

todo. Lane D. Waits on API-79 (story XP), CON-92 (the hero and the party seated), MAP-57 and MAP-59 (the paper and the companions). The longest content row; split by stop in the PR if it grows. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.

2026-12-14: API-79 built story XP as a scene's `endings[]` and the DM command `end_scene{ending}` (protocol §4.14). This row also adds `endings` to the text-scene header (`crates/nat20-table/src/pack/text_scene.rs`, expanded into the scene file) and the Narrator's `end_scene` tool (`agents/dm.rs`, `tools.rs`, the text-scene check's tool list).

2026-12-26: the text-scene header takes `endings` already, and the Narrator's `end_scene` tool with the deed index's count of `endings[].remember` landed with MAP-71 (The Yellow Flag needs both first). What is left here is the three stops themselves.

2026-12-27: the scenes are written (nat20-studio `references/prologue/`, seven scenes). They cannot be a pack yet: nothing seats one, then two, then four of the company, stands the one who left as a person, or passes the table to the Mill with what the hour earned. `docs/design/prologue-party-and-handoff-design.md` and decision 0169 (both Proposed) say how; the rows for its PRs come when Stas accepts it. Not waiting on it: the Halfway yard's place record and plans, and the prologue's people in `npcs.json`.

2026-12-28: Stas answered the design's five cards (the Mill's title page between the two; level 2 after a lost yard; the unsigned hero written beside the paper; a dead companion stays dead; a cut prologue starts again), and the design and decision 0169 are Accepted with them. The rows for the design's ten PRs are Yan's, next. The two places with their plans and the five people are written and wait in nat20-studio (studio #56, studio #58).
