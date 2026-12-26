---
type: Task
id: ENG-94
title: "Report Mirror Image's dice when they let the hit through"
pri: P2
dest: Fork
size: S
state: done
---

Core rolls a d6 for each image when an attack hits (`systems/mirror_image.rs`). When no die shows a 3 or more, the hit stands and core drops the dice: no field of `D20CheckResult` has them, so the wire can't log a roll the engine made (Rule 4), and the table can't say why the images didn't help. Vera asked exactly that of a fight's log (CON-126): "Two copies should still be standing. Why did this one reach her?"

Done: core keeps the dice on the result in both cases; after a pin, the `mirror_image` roll is logged with `failure` too, the seat has its line, and `contract/protocol.md` §6 and the fixture follow (Rule 1).

Lowest layer (decision 0080): a test with no model (core, then table).

## Status

done 2026-12-26: core keeps the dice on `D20CheckResult.not_diverted` (core #264); the `mirror_image` roll is logged with `failure` (contract 1.0.0-dev.103), and the seat says that the images fooled nobody. Filed 2026-12-26 from CON-126.
