---
type: Task
id: MAP-38
title: "People records: one record per speaking person, with a portrait, and faces found by the person"
pri: P1
dest: Ours
size: M
state: partial
area: "7. Maps and scenario (E7)"
---

Design §4.1, PR 1. Everyone who speaks in the three packs has one record in `worlds/wend/npcs.json`, and the page draws a person's face from it.

Done means:
- Every person record gains `portrait`, a 512 px JPEG in `worlds/wend/portraits/`, cut from the final drawn set (`/mnt/project-files/assets/generations/portraits-drawn-v1/`, Stas 2026-11-28).
- Bertil, Snitt and Gritch join the people file with no `place`, with `names`, `look` and `look_ru` from Zoya.
- The Silent Mill's `adventure.json` `npcs[]` entries gain `person`; names, look and portrait come from the record, the pack keeps its DM prose and `creatures`.
- The page finds a face by the creature's `npc` (the person's id) first, by its handle only for kinds, so Gritch (`boss`, `npc: gritch`) has his. The build cuts the 128 px faces from the records; `game/src/page/portraits/` keeps the party and the kinds.
- A person with no portrait is drawn by their initial; the dashed ring and the corner list go behind the developer switch.

Check: the people file, the `person` links and every named portrait file: test, no model (`pack:check`). A face for each Mill person, Gritch included: test, no model (page e2e). Zoya's look lines and Vera on a person's card: a person.

Takes over CON-26's open items on faces (Gritch, Snitt).

## Status

partial. The data half landed (table PR on branch `table/registries-map-38-people-records`, 2026-11-28):
- `portrait` on every person record (`nat20-world` checks it is a plain `.jpg` name), 18 faces at 512 px in `worlds/wend/portraits/`, cut from the drawn finals.
- Bertil, Snitt and Gritch in `worlds/wend/npcs.json` with no `place`, proper-name forms only; look lines by Zoya, two words changed after Vera (fallback).
- The Mill's `npcs[]` carry `person` and only their title forms («староста», «мельник»): the Wendford cards say "the miller's apprentice", so a title in the world roster would name Bertil on a card that does not cast him. `readSkeleton` fills name, `name_ru` and forms from the record; `pack:check` refuses an unknown person, a name beside a person and a missing portrait file.

Open, the page half, after Sign in with ChatGPT rewrites the client: a face by the creature's `npc` first, the 128 px faces cut from the records, the initial instead of the dashed ring outside the developer switch, and the page e2e. Zoya's board, owed: the s4 captive should carry `npc: snitt` so his face and look meet the right goblin; the prose says green teeth where the portraits show yellow (Stas's call).

Written 2026-11-28 from `docs/design/registries-and-picture-book-design.md` §11, after Stas accepted its §9 recommendations (card in the thread, 2026-11-28).

2026-12-04 (table PR "MAP-38 drawn faces for the app"): `GET /art/portraits/<file>` serves a person's drawn face from `worlds/<world>/portraits/` when the world has it, else the page's older one, under the same gate (a face once met). The native app's faces are these; the page keeps its build. Open: Gritch's face by `npc` (his handle is `boss`), the page's own faces from the records, and the initial for a person with no portrait.

2026-12-05, decision 0116 (characters design, table #617): the `portrait` field this row added, and `nat20-world`'s check of it, go with MAP-49, which keeps every face in `worlds/wend/portraits/` by id; so do the party's and the kinds' faces that stayed in `game/src/page/portraits/`. MAP-49 also takes the open item "the page's own faces from the records". The Mill's title forms («староста», «мельник») leave the pack for the person's `names` with MAP-48 (Stas, design §7 q7): "the miller's apprentice" linking to Bertil on a Wendford card is true, so this row's reason for keeping them in the pack no longer holds. Left here: Gritch's face by `npc`, and the initial for a person with no portrait.
