---
type: Task
id: ENG-64
title: "Core: monster spellcasting and the Cultist Fanatic"
pri: P1
dest: Fork
size: M
state: done
---

Design §13 C2, §7.2; scope §2 item 3; exit row 9.

Done means: a monster definition carries spells with uses per day in core (Rule 6); the Cultist Fanatic lands from SRD 5.2.1 with Hold Person, and Light and Thaumaturgy named in her list on the narrated-spell shell; the block quoted and each trait built or left out by name; a test per clause in `core/tests/`; PROGRESS.md rows; `cargo test --locked` green. The Cultist is MON-15's, not this row's.

## Status

done 2026-12-25: core #260, on the table with the pin of 2026-12-25 (6fb2cbf). A stat block may carry `spellcasting`: an ability and spells at will or with uses a day. The Cultist Fanatic is the first to cast from it: Command, Hold Person, Light and Thaumaturgy. Left out by name: Spiritual Weapon (ENG-66).

Filed 2026-12-13 (Yan).
