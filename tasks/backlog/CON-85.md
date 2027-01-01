---
type: Task
id: CON-85
title: "A downed foe keeps its name on the yard"
pri: P2
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

On "Who's where" a foe who is down showed as "Goblin_7" in Stas's phone game of 2026-12-13 (nat20-runs `runs/the_silent_mill-2026-12-13T20-49-46-097Z`). A downed foe leaves `situation.creatures` but stays in `positions` and `down`, and the app names it by `hello.names[handle]`, else the handle with a capital (nat20-app `Screen/Moves.swift` `shownName`, `Screen/Page.swift` `named`); monsters are not in `hello.names`.

Done, recommended: the app keeps the last name the panel gave each handle and names a downed one by it (nat20-app only, no wire change). The other way, sending `shown` at an English seat too, changes the seat contract's meaning and its hash, so the installed app refuses the table until it is rebuilt.

## Status

todo. Found in CON-55 row 5.

CON-161 draws the page anew and closes this with it.
