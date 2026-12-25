---
type: Task
id: API-94
title: "An item's state on the wire: attunement, charges, the rolls, destruction, the roster"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done (design PR 20, rules T2, T3, T7, T8, Rule 1): attuning (held pending on the creature and applied at the next rest the scene offers, Zoya), `ItemLine.attunement` and `charges` on the owner's and the DM's sheet only (Rule 3, the visibility scan), the dawn and last-charge rolls, `item_destroyed`; the roster saves attunements and spent charges and a new session restores them. Lowest layer: fixture replay, the visibility scan.

## Status

todo, after API-92. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).

2026-12-25: a carried magic item (Pearl of Power, Gem of Brightness, Stone of Good Luck) works only after `systems::attunement::sync_carried` runs for its holder, and charges come back only when the table calls `systems::charges::regain_at_dawn`. The table calls neither yet (pregen, loot and give add items without it): this row wires both.
