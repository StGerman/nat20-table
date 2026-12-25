---
type: Task
id: API-97
title: "Draw or stow one weapon as part of each attack"
pri: P2
dest: Ours
size: S
state: todo
area: "8. Agents, game loop, interface (all new)"
---

SRD 5.2.1 lets a creature equip or unequip one weapon with each attack of the Attack action, beside the turn's one free object interaction. `equip` (API-90) knows only the free interaction, so a character who picks a fallen sword up off the ground this turn has spent it and can't take the sword in hand until the next.

Done: a second weapon change is served on a turn whose attack pays for it, before or after the attack, once per attack; the fixture shows a sword picked up, drawn and swung in one turn. Lowest layer: fixture replay, no model.

## Status

todo. Found 2026-12-25 while building API-90.
