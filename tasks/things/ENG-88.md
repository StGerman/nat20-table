---
type: Task
id: ENG-88
title: "Weapon properties Light and Heavy in play"
pri: P1
dest: Fork
size: S
state: todo
area: "2. Items"
---

`WeaponProperties::Light` and `Heavy` parse and do nothing (`weapon.rs`: TODO).

Done (design PR 3, rules H1 and L1): Heavy gives Disadvantage on attack rolls to a creature whose Strength (melee) or Dexterity (ranged) is under 13; Light allows the extra attack with a second Light weapon as a Bonus Action, without the ability modifier to its damage unless negative (Nick is Weapon Mastery's, New trades). Ammunition is not counted (Stas, 2026-12-24) and Loading waits for level 5 (cut accepted by Stas). Lowest layer: a test with no model (core).

## Status

todo, after ITM-7. First to cut if the box runs long: L1 (design §14). Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
