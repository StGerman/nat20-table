---
type: Task
id: DAT-13
title: "The landed list in the fork, checked by a test"
pri: P1
dest: Fork
size: S
state: done
area: "2. Items"
---

Done (scope §3 item 9, exit row 3): each landed thing, its rules and dropped fields, and the held items with their box, in the fork; a test fails on a name with no file or a file the list leaves out. Lowest layer: a test with no model (core).

## Status

done 2026-12-26 (core #280): the four seeds in the fork are the list. `srd-5.2.1-magic-items.json`, `srd-5.2.1-equipment.json`, `a5e-magic-items.json` and `a5e-equipment.json` name every thing the game takes; a landed one has its file and an account of what it carries and drops, a held one says in `held` what it waits on (24 of the SRD's magic items, 25 of A5E's, 9 pieces of A5E gear). The seed tests fail on a name with neither, on a held name whose file is in, and on a file with no name. Each item that lands later takes its `held` off there. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
