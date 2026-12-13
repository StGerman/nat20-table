---
type: Task
id: CON-86
title: "A scene's named creature wears its person's face"
pri: P2
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

The Goblin Boss in the Mill's cellar showed the initial "G" in Stas's phone game of 2026-12-13 (nat20-runs `runs/the_silent_mill-2026-12-13T20-49-46-097Z`). Its handle is `boss` with `"npc": "gritch"` (`scenes/s5_mill_cellar.json`), and `worlds/wend/portraits/gritch.jpg` exists, but the art gate and route find faces by file name only (`art.rs` `face_files`: the handle, the handle without its number, the kind), so they ask for `boss.jpg` and `goblin_boss.jpg`, which are not there.

Done: a scene creature with an `npc` is served its person's portrait under the names the app asks for, once the seat has seen it (the gate's rule stays); a test on the cellar's boss. No new faces are drawn.

## Status

todo. Found in CON-55 row 5.
