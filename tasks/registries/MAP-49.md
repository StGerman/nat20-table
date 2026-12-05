---
type: Task
id: MAP-49
title: "One face folder by name: every face in worlds/wend/portraits/, the portrait field goes"
pri: P2
dest: Ours
size: S
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §5 A, §6.1, §6.4 and §6.9 item 3, PR 3 (decision 0116). Today faces sit in two folders: the 18 people in `worlds/wend/portraits/`, the party, the kinds and Gwyn's dog in `game/src/page/portraits/`, with Osric, Bertil and Wenna in both. Every record's `portrait` repeats its id, and no reader needs it: the art route already finds a face by name, world folder first.

Done means:
- Every face in `worlds/wend/portraits/` as `<id>.jpg`, a kind's by kind (`goblin.jpg`, `wolf.jpg`, `giant_rat.jpg`): the party's four and the goblin from the drawn set at 512 px, as MAP-38 cut the people; the others as they are. `game/src/page/portraits/` goes, and the folder's README says what is where.
- `portrait` goes from `npcs.json`, from the table's person reader and `pack:check`, and from `nat20-world`'s `NpcDef` with its check and test, since nothing else reads it (the crate loses a field and gains no dependency: `world-pure` holds).
- The page's build reads the world's folder (the page is otherwise frozen, decision 0113); the art route's fallback to the page's folder goes with the folder.
- `pack:check` item 3: a person, party member or kind with no face is listed, not refused; the page draws an initial, as today.

Check: the art route serves each face from the world's folder; `pack:check` lists a planted missing face and passes; the page builds with every face: test, no model (`art.test.ts`, the pack-check test, CI job `page`). The party's drawn faces in the app: a person (Stas, in exit row 6's tour).

Amends MAP-38's done item on `portrait`, and takes its open item "the page's own faces from the records".

On MAP-48 (same reader and `pack:check` files).

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §8, after Stas answered its §7 (10:05Z, all as recommended). Lands only after table #617 merges. Price 10 to 15 USD (file moves, one field out, one check turned to a list, the build's folder); Stas's review about 0.25 h. The world's faces are 512 px where the page's are 128: embedded as data URLs they grow the page's `main.js` by about 1.5 MB, so the PR says how the page takes them (as data URLs, or as files beside the page as it already lays out the place pictures), with no new dependency (Rule 9).
