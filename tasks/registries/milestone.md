---
type: Milestone
title: "People, places and the picture book"
description: "Every person and every place the table shows has one committed record, read by the engine, the DM and the page alike, and the page reads like a picture book: a chapter opener for each new place, the map as a second page, the story set in Literata; no number until Stas gives one"
state: open
---

# Goal

One record per person and one per place, and the page that shows them as a book. Two halves that ship as one milestone because the second has nothing to draw without the first (Stas, 2026-11-24 «NPC вместе со сценами и новым UI»; merged into one milestone 2026-11-28).

**People.** `worlds/wend/npcs.json` is the one people file. Everyone who speaks in the three packs is in it with `names`, `look` and `look_ru` and a `portrait`. That brings in the Silent Mill's Bertil, Snitt and Gritch, and gives the Mill's Osric and Wenna the same record as Wend's. Their deaths are MAP-31. The inventory is `/mnt/project-files/assets/npc-registry.md` (2026-11-21).

**Places.** One file per place, `worlds/wend/places/<id>.json`: where it is on the Wend map, its names, a player-safe look by Zoya, its anchors and props (each with `solid`, `cover`, `height_ft`, and `leads_to` on a door), its pictures by time and state, and its drawn plans. A scene names its `place` and adds only its start `spots`. Today 14 scenes draw 8 places; the 8 stock places for the living world (ford, toll bridge, roadside camp, crossroads, farmyard, inn yard, forest clearing, roadside ruins) are not in this milestone: they come with the first card that sends the party there (Stas, 2026-11-28, design §9.8).

**The picture book.** The page from the prototype ([Picture Book Table](https://claude.ai/artifact/8mAsZEZfHCFXtt4eUQPebd), v6):
1. A new place, or a place whose picture the party's deeds changed, opens a chapter: its picture full width, the place name lettered on it with a shadow, a light parallax, and a drop cap on the first line told there. Going back to a place that looks the same opens no chapter. A person met inside a chapter sits in the line, on the phone and the Mac.
2. The Mac's wide window is an open book: the right page is the place's picture with its name in the system serif, and it turns with the reading. Moved to CON-39 with the Mac target (2026-12-04); cancelled with it 2026-12-05 (CON-39 wont-do).
3. «Где все» is the nearer layer: a second page that slides over the story, reached by the swipe and the bottom bar of four (the dots and the one-time hint gave way to the bar: Stas, 2026-12-04). Under the lens lies the place's painted plan («План землемера», day or night, light or dark) or its drawn layout.
4. Type and marks by decision 0098: Literata for everything the Narrator says, the system font for the table's controls, Lucide marks always beside a word, "Roll no. 11" on the page while `r11` stays in the log.
5. The party's map (MAP-40, design `docs/design/party-map-design.md`, decisions 0104 and 0106): «Карта» by a button and as the third page after «Где все», the Dead Man's pencil corrected in the company's ink.
6. All of it is drawn by the native SwiftUI table in StGerman/nat20-app, which builds its own screen from the seat's events; the page here is the oracle for the port and then frozen (decision 0113; nat20-app #13 design, #14 spec, #15 system design, merged 2026-12-04).

Design: `docs/design/registries-and-picture-book-design.md`. Inputs: the type page [Fine Print Type](https://claude.ai/artifact/8ES1MCH37c58PVsex4rLRj), the design system [Fine Print](https://claude.ai/artifact/4JAabAo9XsvNAPPzVgKMsB), the scene style `/mnt/project-files/assets/generations/scene-style-v1/STYLE.md`, the plate picks `/mnt/project-files/assets/generations/scenes-v1/picks/`, the scene-map page https://claude.ai/artifact/GhBDV6JZMuER1TcHsLUtgN, and the half-built opener `/mnt/project-files/engine/picture-book/chapter-opener-2026-11-27.patch`.

# Out

- Houses, fences and cover that work: «Walls and cover». Doors you go through: «Rooms you can enter». This milestone writes their fields and uses none of them.
- Pictures drawn while the game runs (Stas: maybe after Sign in with ChatGPT).
- The player fact "what we learned in this place": deferred again (design §9).
- Printer's signs other than the drop cap (§, †, three dots): still proposed by decision 0098.
- The 8 stock places for the living world (design §9.8).
- Any change to the engine wire or the contract crate, except one: 0104's margin notes in the world view, MAP-40's PR 1 (Stas put MAP-40 in this milestone, 2026-11-28).

# Exit criterion

Each row names its lowest layer (decision 0080).

1. Every scene of the three packs names a `place` and its `spots`; every anchor id a scene uses today survives, and every change of position is listed in its PR: test, no model.
2. `pack:check` holds every place: record, layout, look in both languages; every prop with `solid`, `cover`, `height_ft`; no start spot within 5 ft of a prop; no lettered spot: test, no model.
3. Everyone who speaks in the three packs has one people record with `names`, `look`, `look_ru` and a face by id: a person's or a kind's in `worlds/wend/portraits/`, a party character's in `characters/<id>/face.jpg` (decision 0116 drops the `portrait` field, MAP-49); the page finds a face by the person's id, so Gritch has his: test, no model.
4. The table picks a place's picture by place, time, deeds and who stands there: the storeroom with Snitt only after `snitt_yielded`; no picture with a person who is dead or absent; the seat sends no picture before the scene's opening is told, a held campaign scene included; the Narrator's brief carries the picture's `shows` line: test, no model (seat-wire replay). Zoya reads each picture and plan against its scene: a person.
5. The app: its screen equals the page's golden screens both ways on every tape and is never ahead of the telling nor stuck behind it, and a screen rebuilt by `resume` equals the live one (CON-42, CON-44); a chapter opens on a new place or picture with picture, name and drop cap; no parallax under Reduce Motion; the pages open by the bar and the swipe; Literata ships with its licence; a roll reads "Roll no. 11" while the transcript still cites `r11`. SwiftPM on tapes and UI tests on the simulator: test, no model.
6. The tour pictures, light and dark, next to the prototype's screens look like it: a person (Stas).
7. After each Mill person's death (the deeds are written today), Scene 6 has its line for the dead and Scene 5 writes no `wenna_saved` beside `killed_wenna_thorne` (MAP-31): test, no model. The Narrator tells it plainly: a live run smaller than an exit run.
8. Vera (fallback) reads the new lines: the title page of an unpainted place, "roll no. 11", a person's card, and the screens before the table: a person.
9. Scene-size live runs on one build, judge on: Scene 3 into 4 on both yard endings, a death into Scene 6; then Stas plays *The Silent Mill* Scene 1 to 6 on his iPhone, on the native table, on the same build: live runs smaller than an exit run, then a person. In place of 0043's all-AI full run, which sees no page and may roll neither a surrender nor a death (decision 0101).
10. The party's map, MAP-40's rows (design §2): Rule 3 on the seat's map, its pieces and its drawings, bases with nothing that can be hidden, no company line before the narration that tells its deed, every position fresh, the client's button and swipe (native SwiftUI in nat20-app, Stas 2026-12-03): test, no model. The bridge stack on Stas's iPhone and Vera's read: a person. The Narrator tells the outcome before its line shows: inside row 9's live runs.

# Tasks

Written 2026-11-28 after Stas accepted the design's §9 (card, "Да, все"), in the design's §11 order:

1. MAP-38 people records and faces (PR 1)
2. MAP-39 place records; scenes name place and spots (PR 2), on MAP-38
3. AGT-159 the picture pick, `SeatPlace`, `shows` in the brief (PR 3), on MAP-39
4. CON-28 Literata, marks, "Roll no. 11" (PR 4), on AGT-159
5. CON-29 the chapter opener and meetings in the line (PR 5), on CON-28
6. CON-30 «Где все» as the second page (PR 6), on AGT-159
7. CON-31 the shell's colours and the Mac's right page (PR 7), on CON-29
8. MAP-31 the deaths, reading side (PR 8), beside them, after Zoya's board
9. MAP-40 the party's map (its own four PRs, design `party-map-design.md` §11), added by Stas 2026-11-28; its PR 4 in nat20-app, native SwiftUI (Stas, 2026-12-03)
10. AGT-160 the exit runs, last

Rewritten and added 2026-12-04 for the native app, after Stas merged nat20-app #13, #14 and #15 (decision 0113). CON-28 to CON-31 are now app rows; the order of the app's PRs (nat20-app #13 §14):

- CON-40 the pause leaves the table, then CON-41 the QR code on the Mac (both before CON-42)
- CON-42 lossless `resume`, `hello`'s `seq`, the golden screens, the art route, the hash over bodies (table PR 1)
- CON-43 the app's `Seat` module (app PR 2), then CON-44 its `Screen` module against the goldens (app PR 3)
- CON-28 the frame, theme and the screens before the table; the WebView leaves after CON-37 (app PR 4)
- CON-29 chapters and meetings (app PR 5, needs AGT-159), CON-30 Who's where (app PR 6, needs MAP-39), CON-31 People and «Лист» (app PR 7), MAP-40's PR 4 the Map (app PR 8, needs MAP-40 PR 3)
- CON-45 developer mode and the recorder (app PR 9, needs only CON-44): wont-do 2026-12-05, mode built in nat20-app #20 and #30

CON-26 and CON-27 (moved in from Glass Table by decision 0099) close when MAP-38, MAP-39, AGT-159 and CON-29 take their open items.

Added 2026-12-05 from `docs/design/characters-design.md` §6.9 and §8 (table #617, decision 0116), after Stas answered its §7 and gave its three inputs (10:30Z: any character at any table, the world is the pack, the quest is the unit). One after another, since each changes the pack reader and `pack:check`; the first lands after the text-scenes stack (table #604):

- MAP-47 characters are anyone's: `characters/<id>/` with build, header and card, `world.json`'s default table, the play command names who sits; the packs' `party[]` and `cards/` go
- MAP-48 people: `people/<id>.md`, titles join the person's `names`, Odda's new Way Back turn (P1), the Rule 3 test
- MAP-49 faces by name: people and kinds in `worlds/wend/portraits/`, a character's in its own folder; the `portrait` field goes
- MAP-51 the company written once: `worlds/wend/company.md`, cards without the world, each character's tie to Wend; Zoya reads it

Step 3, quests and the world as the pack, is MAP-50 in `tasks/cards-become-scenes/`: it moves the packs as their scenes convert. The five rows and MAP-43's stances: build 123 to 179 USD, Stas's review 2.85 to 4.0 h, no run bought.

# Answered before the design (Stas, 2026-11-23)

1. Houses: wanted, but only with pathfinding and a way in, so they come with «Walls and cover» and «Rooms you can enter».
2. Mill-yard cover: real geometry, in «Walls and cover».
3. N = 8 prepared places, as proposed.
4. The player fact for "what we learned in this place" waits for this milestone's design (it stays out: design §9).

Earlier, 2026-11-21: the scene's text always wins over its anchors; the map and its cache are by place; layouts are drawn by hand and committed. 2026-11-24: the chapter opener, the story filling the screen, the map as the nearer layer, one tab with two pages and dots, «Лист» and «Люди» as tabs, a cross-fade under Reduce Motion. 2026-11-27: meetings in the line on the Mac too; parallax, a shadow and the drop cap belong here, not in Glass Table. 2026-11-28: type and marks (decision 0098), the scene style «E amber + Герман», the Snitt storeroom only after a surrender.

# Art references

The portrait and scene look starts from a private moodboard (2026-11-23, 2026-11-28: Aleksandra Zheleznova, Disco Elysium concept art, Aleksei German's «Трудно быть богом»). It lives in the project files only, `/mnt/project-files/assets/moodboard/`, is never fed to a model by name and never enters a repo or the product (Rule 7). The scene style rule is `scene-style-v1/STYLE.md`; the portraits are final in their own style, pencil under thin oil on a sky-stroke field (Stas, 2026-11-28; `/mnt/project-files/assets/generations/portraits-drawn-v1/`, 23 faces).

# Status

open, no number. Opened 2026-11-21 («Давай объединим NPC registry and Places registry в один milestone»); the picture book merged in and its UI put in scope 2026-11-28 («People and places registries merge with Picture-book milestone и внеси UI в scope этого milestone сразу»). Order (Stas, 2026-11-23 and 2026-11-24): Glass Table → Sign in with ChatGPT → this milestone → «Камень A». The folder keeps its name, `tasks/registries/`.
