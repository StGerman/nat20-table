# 0106. The party's map: a baked base, and an overlay the page draws from the seat's data

- **Status:** Proposed
- **Date:** 2026-11-28
- **Decided by:** Stas, in part. He asked for MAP-40 and a short design on 2026-11-28 (card «Сейчас: дизайн»: "where the map sits in the app, its layers, its data; for my review before any code"). Lev Neiman proposed option C in `docs/design/party-map-design.md` §4 and §10.1. Stas merged the design (table #533) and answered its §10 in the thread on 2026-11-28: C as proposed, the generator in the repo, the two hands through the design guide first. Open: which client draws the overlay (design §10.9). This record becomes Accepted when that is answered.

## Context

The party's map exists only in the project files (`worlds/wend/mapgen/`). One script draws a whole sheet per state of the world: relief, water, roads, the places' signs, the surveyor's names, the margin notes and the drawings, in one picture per language. Two sheets: the area around Wendford (2048 x 1536 px) and the Wend (2744 x 1510 px). The table has to show the sheet that fits the seat's state, and that state changes during play. A place is discovered, or a deed writes a company line (decision 0104).

Facts checked, on main 86639f7 and the project files:

- **What changes in play.** Eight area signs are tied to a place and show on its discovery; the five region signs are public from the start. Four roads in `map.json` lead to places undiscovered at the start (`slope_track`, `barrow_path`, `sheep_trail`, `salt_road`); the generator's `hiddenRoads` holds only two of them, so the bake takes the list from `map.json`. There are 16 notes (5 in the company's hand), 10 drawings (7 company), and 13 lettered names, 7 of them tied to a sign. Every lettered word exists in English and Russian.
- **Sizes.** Measured on `out/*-working-signs-k0.043.png`, which still has its signs: a base without its letters weighs 402 KB (the Wend) and 342 KB (the area) as WebP q85, and 624 and 509 KB as JPEG q85. The cleaned drawings are 67 to 243 KB each as PNG.
- **Layout.** The note blocks are laid out once, in the fullest state, and saved (`out/*-notes-layout-signs-{en,ru}-k0.043.json`), so a note never moves between states. Positions are in sheet pixels.
- **Fonts.** The stranger writes in Bad Script, the company in Caveat (Stas swapped them on 2026-11-28), the names are in Literata. All three are SIL OFL 1.1 (the name tables of the two hands point at the OFL). The project folder has a licence file for Literata only.
- **The client.** The SwiftUI apps, the old shell today and StGerman/nat20-app later (0105), load the page that the table server serves. So the page is the one place that draws.
- **The words still move.** On 2026-11-28 alone, «площадь» replaced the green's Russian name and Hollin Hills was lettered on the Wend.

## Options

### A. A whole sheet per state, baked
- Pro: no drawing code in the page. What the page shows is exactly what Vera read.
- Con: the states multiply. Discoveries times deeds is about 20 states for the area sheet today, times two languages, at about 700 KB each, and the count grows with every pack.
- Con: every word change means a rebake.
- Con: the page holds pictures of states the party has not reached, so Rule 3 rests on file names.

### B. A baked base and baked pieces
Each note block, in each state its chain can reach, is baked as a transparent picture per language, and the page lays the pieces over the base.
- Pro: a thin page: pictures placed at positions. No hand fonts in the page.
- Con: every word change means a rebake of the pieces.
- Con: the set of pieces has to follow every chain that can be reached (the bridge alone has nine).
- Con: a piece is a file the server must refuse until it shows.

### C. A baked base, and an overlay the page draws (recommended)
The base holds only what is the same for every party at every moment: paper, grid, relief, water, woods, the bog, and the roads between places that are public from the start. Everything else reaches the seat as data, with its position: signs, names, the roads found later, notes, drawings and the party's mark. The page draws it as one SVG.
- Pro: one base per sheet, with no letters, for both languages.
- Pro: a word change is a JSON edit plus a relayout check. The page draws the same lines the player agents read (0104's world view).
- Pro: Rule 3 holds by construction. An item reaches the page only when the seat's player view holds its id.
- Con: the page gains the drawing code (taken from `notes.ts`), a pinch-zoom, and two more font files.
- Con: WebKit's text metrics differ slightly from those of the Chromium that laid the notes out. Blocks keep their frozen anchors, so the risk is a line that runs a little long, caught by eye on the tour pictures.

### D. The table renders the sheet at run time
- Pro: the page receives one picture.
- Con: a browser engine inside the table server, seconds of work for every change, and one picture per window and language.

## Decision

C, the base baked and the overlay drawn by the client, as far as Stas has answered (design §10.1). It is the smallest option that keeps up with words that change weekly. It is also the only option where Rule 3 follows from what the seat is sent, not from which files exist.

## Consequences

- **Data in the repo.** `worlds/wend/margin-notes.json` holds the notes and the drawings, read by the engine (0104). `worlds/wend/sheets/` holds `names.json`, the two base pictures, `layout.json` (every position, per sheet and language, with a hash of the words it was laid out for) and `drawings/*.webp`. Caveat and Bad Script go in `game/src/page/fonts/` with their `OFL.txt`, after Stas has seen them in the design guide «Fine Print» (design §10.6).
- **The generator lives in the repo,** `tools/mapgen/` with its inputs (Stas, 2026-11-28; design §5.1). Whoever changes a word, a sign or a road reruns `npm run map:bake` and commits its output. `pack:check` fails on a stale layout. The coast study stays in the project files until the coast changes again.
- **The table** builds the seat's `map` from the seat's player world view, `layout.json` and the scene's place record. It serves a drawing's file only while the seat's map names it.
- **Decision 0098** gains two faces in the page, for the hands on the map only. They are part of a drawing: neither the Narrator's text nor the table's.
- **Rows** are Yan's: MAP-40 and the PR list in the design's §11.

## Revisit when

- A playtester or Stas finds a line on the page set wider than its block, more than once. Then bake the note blocks (B).
- The coast changes again. Then the coast study follows the generator into the repo, with its Python tooling decided then.
- nat20-app draws the table natively instead of loading the page. Then the overlay moves to Swift, and B's thin client is worth more.

## Sources

- `docs/design/party-map-design.md` (Proposed).
- Project files `worlds/wend/mapgen/`: `working.ts`, `notes.ts`, `glyphs.ts`, `views.json`, `notes/*.json`, `out/*-signs*`, `fonts/`.
- Decisions [0067](0067-one-language-at-the-seat.md), [0098](0098-story-type-and-page-marks.md), [0102](0102-wend-turned-a-quarter.md), [0104](0104-margin-notes-on-the-party-map.md), [0105](0105-the-device-carries-the-model-call.md).
