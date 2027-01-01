---
type: Task
id: DAT-15
title: "Core: what waits only on monster spellcasting: Green Hag, Lamia, Druid, Dryad, Priest, Priest Acolyte, and Sanctuary, Dissonant Whispers"
pri: P1
dest: Fork
size: M
state: done
---

The roadmap lands these with The Godmother, whose rows hold only the Cultist Fanatic; exit row 1 needs them all.

Done: the six blocks, two spells from SRD 5.2.1, each clause built or named as dropped. Two or three PRs of one kind. Suggestion is ENG-93's.

Lowest layer (decision 0080): a test with no model (core).

## Status

done, 2027-01-01. Sanctuary and Dissonant Whispers are core #305, what a stat block may change in its spells is core #306, and Green Hag, Lamia, Druid, Dryad, Priest and Priest Acolyte are core #308; the pin that holds them is this row's PR. A creature's flight from Dissonant Whispers reaches the log in the PR after it (`contract/fixtures/whispers.jsonl`).

Dropped by name, each with its box in `core/tests/data/monsters/<id>.test.json`: the Green Hag's Coven Magic, Amphibious, swimming and Mimicry; the Lamia's Leap, Geas, Major Image and Scrying; the Druid's and the Dryad's Entangle, the Druid's Moonbeam, the Dryad's Tree Stride; the Priest's Spirit Guardians and Dispel Magic. For writers: `docs/bestiary-use-with-care.md`. Of the two spells nothing is dropped.

Filed 2026-12-25 from the recount of 2026-12-24 (`lands_with` = the Godmother), needed by design §13 PRs 10 and 12 (table #906).
