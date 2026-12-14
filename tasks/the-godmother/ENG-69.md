---
type: Task
id: ENG-69
title: "Giant Spider: Climb Speed and Spider Climb"
pri: P1
dest: Fork
size: M
state: todo
---

Design §16 item 5 (Lev's answer, accepted by Stas 2026-12-14), §7.2, §7.4. The SRD 5.2.1 block has "Speed 30 ft., Climb 30 ft." and "Spider Climb. The spider can climb difficult surfaces, including along ceilings, without needing to make an ability check." Both are inside the block; nothing is added to the creature.

Done means: in core, the Giant Spider (and the Giant Wolf Spider, whose block has the same trait) can move along walls and the roof of the chamber at its Climb Speed with no check, and a creature on the roof is out of reach of a melee attack from the floor; the monster's brain may end its turn there; a test in `core/tests/` for each clause; the PROGRESS.md row; clauses left out are a note. Lowest layer: a core test, no model.

Not in this row (Stas, 2026-12-14): a thread that can be cut to ground her, decided on the gate's table (ENG-67); hunting whoever carries the light, not built.

## Status

todo. Filed 2026-12-14. Waits on MON-24 (the Giant Spider's block, `tasks/srd-bestiary/`). Gates ENG-67: the first seeded table is run with the climb in, because reach decides how fast she falls. Size is a guess until someone reads how core holds vertical movement; the Wings milestone may own part of it.

2026-12-14 (from the bestiary's thread): the SRD Giant Spider landed in core with core #153. Its Web is an effect with a web of AC 10 and HP 5 that any armed creature can attack (`action.attack_web`); Climb Speed, Spider Climb and Web Walker were dropped there with the note `walls`, so this row no longer waits on the block, only on a table pin that holds it (API-78, `tasks/srd-bestiary/`). Not modelled in core: a web as a thing on the map, and one web that holds several creatures.
