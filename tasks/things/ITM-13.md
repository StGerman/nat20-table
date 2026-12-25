---
type: Task
id: ITM-13
title: "Narrated magic items, with Sending Stones and Oil of Slipperiness's anointing"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Done (design PR 12, rule N1): the 16 narrated items through the narrated shell (ENG-55); the Wand of Magic Detection casts through Cs1; Sending Stones as a narrated action and Oil of Slipperiness's anointing as an item effect, with no spell file (New trades does not build Sending or Freedom of Movement, 2026-12-24); the Oil's pouring waits on zones. Lowest layer: a test with no model (core).

## Status

done 2026-12-25: core #214, with an account for each item. Fifteen items are narrated: the engine records the use and spends the item or its charge, and the Narrator tells the rest. Core plays these parts for real: the Decanter's Geyser, Dust of Dryness on an Elemental, the Goggles' Darkvision and the Wand of Magic Detection's Detect Magic. Sending Stones send as their own narrated action, with one charge for the pair until dawn. The Oil of Slipperiness's anointing is an 8-hour item effect; its pouring waits on zones. The table pins it in this PR.
