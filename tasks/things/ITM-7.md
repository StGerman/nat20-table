---
type: Task
id: ITM-7
title: "Starting gear: the missing weapons and armour, ammunition, foci, packs, tools and tool proficiency"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Core has 19 of the SRD 5.2.1's 38 weapons, 11 of 13 armours, 8 of 81 adventuring gear entries and no tools (scope §2). New trades' classes start with gear core lacks.

Done (design PR 1, `docs/design/things-design.md` §14): the equipment seed under `core/tests/data/`, its script and a numbers test against the SRD 5.2.1 wiki; the 19 weapons (the words `ammunition` and `loading` parse, no rule), Padded Armor, Ring Mail, the five kinds of ammunition as data, the foci, the seven equipment packs and what they hold (U1), the 26 tools and their variants as items, tool proficiency as a type a class, background or feat can grant (P1); the four backgrounds' own gear and tools. Every number checked against the wiki, never from memory. New trades writes the `mastery` field on base weapons in its own PR. Lowest layer: a test with no model (core).

## Status

done 2026-12-24 in core #183 (merge commit 1c0c69d): the seed, 111 item files, tool proficiency (classes, backgrounds, the Soldier's Gaming Set choice) and packs that unpack into their contents; the table pins it in API-91. First Things core PR; New trades' starting equipment and its Bard, Rogue, Druid and Monk tool grants wait on it (agreed between the threads, 2026-12-24). Branch off fork `master` after the upstream sync (core #180). Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
