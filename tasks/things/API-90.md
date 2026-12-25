---
type: Task
id: API-90
title: "`equip` and `unequip`: wear and wield a found thing, weapons and shields in a fight too"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

The contract has no `equip`: a found sword, shield or cloak stays in the pack for good (design §2 item 1).

Done (design PR 14, rule T1, Rule 1 in order): `equip` and `unequip` and their events; a weapon or a shield is drawn or stowed in a fight as the turn's one free object interaction, armour only out of a fight (Stas, 2026-12-24); the fixture; the DM's two tools. Lowest layer: fixture replay, no model.

## Status

done 2026-12-25: contract 1.0.0-dev.92, protocol §4.20, fixture `equip.jsonl`, the DM's `equip` and `unequip`. A Shield costs the Action in a fight, not the free interaction this row and the design's answer 6 name: Stas asked for "in a fight too, by the SRD", and SRD 5.2.1's armor table gives a Shield the Utilize action to don or doff. A worn cloak or ring also keeps its slot in the roster. Drawing a weapon as part of an attack is API-97.

Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
