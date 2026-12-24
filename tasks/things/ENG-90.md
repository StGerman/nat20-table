---
type: Task
id: ENG-90
title: "Charges: per item id, regained at dawn by dice with a roll id, the last-charge roll"
pri: P1
dest: Fork
size: M
state: todo
area: "2. Items"
---

Core has no charges on an item (scope §2).

Done (design PR 7, rules Ch1 to Ch4; decision 0154 C): the charges spent are one count per item id in the world; an item's action states its charge cost and is refused without the charges; at dawn each item that regains charges rolls its dice with a roll id; an item that says so rolls a d20 when its last charge is spent and is destroyed on a 1. A test states that two copies of one charged item share their count. First item: Pipes of Haunting. Lowest layer: a test with no model (core).

## Status

todo, after ENG-89. Item instances (0154 A) are wanted and parked for v2 (Stas, 2026-12-24). Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
