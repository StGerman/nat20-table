---
type: Task
id: MAP-86
title: "The persons wave: Zack, Una, Pete, Lora and Yetta, and what comes back from them"
pri: P1
dest: Ours
size: L
state: partial
---

The four lycanthropes and the Green Hag have their people, accepted by Stas on 2026-12-25 21:07Z, and stand nowhere.

Done: the five of `srd-coverage/tier1-in-the-world/astra-persons/five-people-v2-2026-12-25.md` (shared files) in their scenes: Zack on the water meadows, Una in MAP-72, Lora in MAP-71, Yetta in MAP-81, Pete in MAP-85; a deed for each ending, the refusals and the deaths too; and the carriers still to write: a `yellow_wagon` variant for Zack or his death, a `barrow_lights` variant for Pete, a `gwyn_news` variant for Yetta, Lora on the quay and a second visit to the ship, Rufus's `remembers` lines. Vera reads the final text. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4.

## Status

partial. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 12 (table #906). The four lycanthropes and the Green Hag are in core and in the pin (MON-28, DAT-15). Waits on: AGT-199; the scenes on MAP-71, MAP-72, MAP-81 and MAP-85; the variants on MAP-42, ENG-52 and AGT-164. As one wave it closes after «Ягнятопад» and «Костры», so after Wings and the long tail. Lora stands on the ship in `the_yellow_flag` (MAP-71, studio #32), so the Weretiger's `waits_on` is cleared; her return on the quay and the second visit to the ship are still to write. Una stands in `full_board` (MAP-72, studio #42), so the Wererat's `waits_on` is cleared.
