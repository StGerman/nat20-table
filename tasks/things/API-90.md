---
type: Task
id: API-90
title: "`equip` and `unequip`: wear and wield a found thing, weapons and shields in a fight too"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

The contract has no `equip`: a found sword, shield or cloak stays in the pack for good (design §2 item 1).

Done (design PR 14, rule T1, Rule 1 in order): `equip` and `unequip` and their events; a weapon or a shield is drawn or stowed in a fight as the turn's one free object interaction, armour only out of a fight (Stas, 2026-12-24); the fixture; the DM's two tools. Lowest layer: fixture replay, no model.

## Status

todo. Needs no new core. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
