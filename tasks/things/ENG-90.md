---
type: Task
id: ENG-90
title: "Charges: per item id, regained at dawn by dice with a roll id, the last-charge roll"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Core has no charges on an item (scope §2).

Done (design PR 7, rules Ch1 to Ch4; decision 0154 C): the charges spent are one count per item id in the world; an item's action states its charge cost and is refused without the charges; at dawn each item that regains charges rolls its dice with a roll id; an item that says so rolls a d20 when its last charge is spent and is destroyed on a 1. A test states that two copies of one charged item share their count. First item: Pipes of Haunting. Lowest layer: a test with no model (core).

## Status

done 2026-12-24, core #195. `item.charges` holds `max`, `regain_at_dawn` (`all` or dice with a bonus) and `last_charge_destroyed_on`. The charges spent are kept per item id on the engine state (`ItemCharges`, saved), and a test shows two copies sharing one count. An action's `item_charges` is refused without the charges (`NotEnoughCharges`). `systems::charges::regain_at_dawn` rolls the dice, but the table says when dawn is, and the roll ids and the wire for `ChargesSpent`, `ChargesRegained` and `LastChargeRolled` are API-94. Fixed save DCs such as `15;wisdom` are now possible, and a d3 die exists. First item: Pipes of Haunting. Item instances (0154 A) are wanted and parked for v2 (Stas, 2026-12-24). Pinned by the Things pin bump after ENG-91's first part.
