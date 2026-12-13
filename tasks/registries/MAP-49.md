---
type: Task
id: MAP-49
title: "Faces by name: people and kinds in worlds/wend/portraits/, a character's in characters/<id>/face.jpg, and the portrait field goes"
pri: P2
dest: Ours
size: S
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §5 A, §6.1, §6.5 and §6.9 step 2 (decision 0116). Today faces sit in two folders: the 18 people in `worlds/wend/portraits/`, the party, the kinds and Gwyn's dog in `portraits/` (`game/src/page/portraits/` until CON-56), with Osric, Bertil and Wenna in both. Every record's `portrait` repeats its id, and no reader needs it: the art route already finds a face by name, world folder first.

Done means:
- A person's face in `worlds/wend/portraits/<id>.jpg`, a kind's by kind (`goblin.jpg`, `wolf.jpg`, `giant_rat.jpg`); a character's in `characters/<id>/face.jpg` (MAP-47's folder). The four characters and the goblin from the drawn set at 512 px, as MAP-38 cut the people; the others as they are. `portraits/` goes, and a README says what is where.
- The art route finds a person's or kind's face in the world's folder and a character's in its own folder; its fallback to the page's folder goes with the folder.
- `portrait` goes from `npcs.json`, from the table's person reader and `pack:check`, and from `nat20-world`'s `NpcDef` with its check and test, since nothing else reads it (the crate loses a field and gains no dependency: `world-pure` holds).
- The page's build reads both folders (the page is otherwise frozen, decision 0113).
- `pack:check` §6.7 item 3: a person, character or kind with no face is listed, not refused; the page draws an initial, as today.

Check: the art route serves each face from its folder; `pack:check` lists a planted missing face and passes; the page builds with every face: test, no model (`art.test.ts`, the pack-check test, CI job `page`). The characters' drawn faces in the app: a person (Stas, in exit row 6's tour).

Amends MAP-38's done item on `portrait`, and takes its open item "the page's own faces from the records".

Waits on: MAP-48 (same reader and `pack:check` files), and so MAP-47's character folders.

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §8, after Stas answered its §7 (10:05Z, all as recommended); rewritten the same day for §6 v2 (a character's face in its own folder). Lands only after table #617 merges. Price 12 to 18 USD (was 10 to 15: plus the characters' folder in the art route and the page's build); Stas's review 0.25 to 0.3 h. The faces are 512 px where the page's are 128: embedded as data URLs they grow the page's `main.js` by about 1.5 MB, so the PR says how the page takes them (as data URLs, or as files beside the page as it already lays out the place pictures), with no new dependency (Rule 9).
