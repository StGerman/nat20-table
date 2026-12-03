# The party's map in the app: system design

- **Status:** Accepted in part. Stas merged it (table #533) and answered §10 on 2026-11-28; §10.5 (the dark theme) and §10.9 (the first client) are open.
- **Date:** 2026-11-28, main 86639f7; Stas's answers folded in on main a66275d
- **Milestone:** `tasks/registries/milestone.md` (Stas, 2026-11-28, §10.8). Task MAP-40.
- **Asked by:** Stas, 2026-11-28, card «Сейчас: дизайн»: "write MAP-40 and a short design: where the map sits in the app, its layers, its data; for my review before any code"
- **Builds on:**
  - decision 0104: the margin notes and their contract goals, which this design builds on without redesigning;
  - decision 0102: the Wend turned a quarter;
  - decision 0098: type;
  - decision 0105: the client loads the table's page;
  - the picture-book design §6.4 («Где все»);
  - MAP-39: the place records.
- **Decision:** [0106](../decisions/0106-party-map-base-and-live-overlay.md) (Proposed until §10.9): a baked base and a live overlay
- **Read by:** see §12. Lev's own read of this page is the author's read and grades nothing.

## 1. Summary

A «Карта» button beside «Люди», or one more swipe on from «Где все», opens the party's map: an old surveyor's sheet in a stranger's pencil, which the company corrects in ink. It opens at the party's mark. When a choice writes one of 0104's deeds, the story gets one line after the narration, "New ink on the map.", with «Показать». «Показать» opens the sheet at that note, where the pencil is struck through and the ink appears.

**The retelling:** "The map said the bridge was free. We crossed it out and wrote that we paid, and on the way back we crossed out our own line."

The engine changes no further than 0104 already asks. The seat wire, which is ours, gains one data field, `map`.

## 2. Exit rows

| # | What holds | Lowest layer that tests it (0080) |
|---|---|---|
| 1 | Rule 3: a seat's `map` holds a sign, name, road, note or drawing only when the seat's player world view holds its place, road or note id. A drawing's file is refused unless that seat's last `map` names it | test, no model (seat-map unit test, the file route) |
| 2 | The bases carry no sign, no lettering, no note, no drawing, and no road to a place that can be undiscovered (the list comes from `map.json`: today `slope_track`, `barrow_path`, `sheep_trail`, `salt_road`) | test, no model (the bake's base step draws none); Zoya looks once: a person |
| 3 | Never ahead of the telling (0104 rule 3): with a scripted DM, a company line and its strike first reach the seat after the narration that covers its deed's event. Tested at The Way Back's bridge, in Mill s3 on both endings (where the fight's end is held for `combat_over` while earlier turns are narrated), and on a seat that reattaches between the deed and its narration | test, no model (seat-wire replay) |
| 4 | Every note, drawing, name, sign and road has a position on its sheet in both languages, and `layout.json`'s words hash matches the words | test, no model (`pack:check`) |
| 5 | The page: the button, the swipe on from «Где все» and back at the sheet's edge, the three dots, the opening sheet and zoom, pinch and drag, the switch, the legend, the dot, «Показать» opening the note, the draw-in once, Reduce Motion, dark | test, no model (Playwright WebKit) |
| 6 | On Stas's iPhone at the opening zoom, the bridge stack reads after paying and after the board | a person (Stas) |
| 7 | The Narrator has told the outcome a line records before the line appears | a live run smaller than an exit run (The Way Back's bridge, and Mill s3 into s4, judge on) |
| 8 | Vera reads §6.3 and a screenshot of the bridge | a person |

## 3. Where it sits (question 1)

- **A button and a swipe** (Stas, 2026-11-28: «Я хочу и свайп и кнопке»).
  - «Карта» / "Map" stands among the top tools beside «Люди», with the Lucide `map` mark. The word is in `UI_WORDS` already. The button opens the map from anywhere.
  - «Лист» is no longer a button: tapping the hero's portrait opens the character sheet and the inventory (Stas, 2026-11-28, in the 4a thread: «По нажатию на портрет можно открыть чарник и инвентарь, кнопку лист можно тогда убрать»). That is the client's work, not MAP-40's; «Карта» takes no space from it.
  - The map is also the third page of the swipe: the story, «Где все», «Карта». It slides over «Где все» as «Где все» slides over the story (CON-30), and the dots become three. On the Mac, the same order with a two-finger swipe on the trackpad.
  - On the phone it fills the screen; on the Mac it lies over the story page, and the right page keeps the place's picture.
  - **Pan or page.** On the map a drag pans the sheet. The swipe back to «Где все» belongs to the pager only when the sheet is panned to its left edge, as in Photos, or when the swipe starts at the screen's left edge. At the opening zoom the sheet is wider than the screen, so the edge swipe is the way back that always works; the button and the dots work too.
  - Vera found neither the swipe nor the dots on their own; she finds a word. The swipe is for the player who has learned it.
- **Two scales, kept apart.**
  - «Где все» stays the near scale: this scene, in feet, one swipe from the story (CON-30). «Карта» is the far scale: the valley, and what the party learned there.
  - They stand next to each other in the swipe, but they do not zoom into each other. The sheets are projected (0102) and the plans are in feet, so no single frame runs from one to the other.
  - What links them is the party's mark, which stands on the map place of the scene's place record (§4).
- **The first client: the page** (`game/src/page/`), if Stas agrees (§10.9).
  - The old SwiftUI shell, nat20-app (0105: it "loads the page that the table server serves") and a browser in a checkout all load it.
  - Playwright tests it with no model, and no Swift code changes.

## 4. Layers (question 2)

| Layer | What | Drawn by | Shows when |
|---|---|---|---|
| Base | paper, grid, folds, relief, sea, river and streams, woods, the bog, and the roads between places that are public from the start | baked once per sheet; no letters, so one picture serves both languages | always |
| Signs | each place's surveyor's sign (`glyphs.ts` `signSvg`), except a place whose drawing is its mark (the fire ring) | the page | its place is in `world.places` |
| Names | the surveyor's lettering, in Literata | the page | with its sign; water and terrain names (River Wend, Millbeck, Hollin Hills) always |
| Later roads | every road in `map.json` whose far end is undiscovered at the start: today `slope_track`, `barrow_path`, `sheep_trail` and `salt_road` (the generator's `hiddenRoads` holds only two, so the bake reads `map.json`) | the page, along the baked polyline | the road is in `world.roads` |
| Notes | the stranger's pencil (Bad Script) and the company's ink (Caveat), struck where a showing note is written over them | the page, at the frozen anchor | the seat's 0104 `world.notes` holds them |
| Drawings | the Dead Man's and the company's, with captions; a drawing set `over` a note strikes it (the quill strikes the bridge's B8 line, the wolf the mill's), and one with `mark` stands in place of its place's sign | the page, from the table's file route | as their note (0104) |
| The party's mark | a ring in the page's accent; the one thing that is not on the paper | the page | always |

**The mark** stands at the scene's place record's `in` (MAP-39), or else at `world.at`'s place. On a road it sits on that road's polyline, measured from `came_from`: the polyline is turned to start at `came_from` before the mark goes in at (miles − `miles_left`) / miles. So 9 miles left on the 12-mile bridge road, coming back from the bridge, is 75% of the way from Wendford, not 25%. The page test covers the return trip and turning back. On an undiscovered road only the mark is drawn, never the road.

## 5. Data and state (questions 3 and 4)

### 5.1 What moves into the repo

| What | Where | Size |
|---|---|---|
| Notes and drawings, both languages (0104's data; the engine reads it) | `worlds/wend/margin-notes.json` | about 10 KB |
| The surveyor's names | `worlds/wend/sheets/names.json` (from `notes/place-names.json`) | 3 KB |
| Two bases | `worlds/wend/sheets/{area,region}.webp` | 342 and 402 KB at WebP q85, measured with the signs still in; cap 450 KB each |
| Positions: per sheet, each sign's foot, each road's polyline, each name's and note block's anchor per language, and `words`, a hash of the words laid out | `worlds/wend/sheets/layout.json` | about 10 KB |
| Drawings | `worlds/wend/sheets/drawings/<id>.webp` | 67 to 243 KB each as PNG today; cap 150 KB |
| The two hands, Latin and Cyrillic, each with its `OFL.txt`, once Stas accepts them in the design guide (§10.6) | `game/src/page/fonts/` (Literata comes with CON-28) | TTF 251 and 180 KB; cap 150 KB for both |

**The generator moves into the repo** (Stas, 2026-11-28, §10.7), as `tools/mapgen/`:
- the pipeline: `working.ts`, `notes.ts`, `glyphs.ts`, `project.ts`, `lib.ts`, `region.ts`, `area.ts`, `paint.ts`, `control.ts`, `views.json`, `styles/`, and `render-signs.sh` as `npm run map:bake`;
- its data: `notes/place-names.json` and the frozen layouts, until PR 1 and PR 2 move them to `worlds/wend/`;
- the faces it bakes with, each with its `OFL.txt`;
- its inputs from the coast study, as committed files: the relief (`wend-relief.svg`, 0.8 MB) and the height grid (`heights-seed23.npy`, 2.9 MB), under `tools/mapgen/input/`;
- paths relative to the repo, no longer to `/mnt/project-files`; `out/` ignored. Playwright is in the repo already, so no new dependency.

**What stays in the project files:**
- the coast and relief study (`coastgen/`): it is Python with numpy, scipy and scikit-image, which the repo does not carry, and the coast is settled. Its two outputs move, as above. It follows when the coast changes again, with its own tooling decision;
- the image-model tools (`doodles.ts`, `doodle_clean.py`): they call a paid image model; their output, the cleaned drawings, is what ships;
- `miniature.ts`, unused since the signs replaced the miniatures;
- the previews and the reading pages.

**The bake.** `npm run map:bake` (the moved `render-signs.sh`) gains a mode that writes a base with no glyph, no name and no hidden road, and `layout.json` from each language's fullest state.
- The thread that changes a note's or a name's words, a sign, a road or the relief reruns it and commits the output, as with the pictures.
- `pack:check` refuses a stale layout (row 4).
- Previews then come from the page, as Playwright shots of the layer, so readers see what ships.

### 5.2 What the seat carries

**Who picks.** `projection.rs` picks the notes (0104). The table decides nothing about Rule 3: it joins the seat's player world view (places, roads, notes, `at`) with `layout.json` and the scene's place record.

`map` is a data field on its own seat event (`game/src/table/seat-data.ts`):

```ts
interface SeatMap {
  open: "area" | "region";                  // the sheet with the mark; the area sheet first
  sheets: Array<{
    id: "area" | "region"; name: string;    // the switch's word, in the seat's language
    base: string; size: [number, number];   // the picture's URL; sheet px
    mark?: [number, number];
    signs: Array<{ place: string; kind: string; at: [number, number] }>;
    names: Array<{ text: string; style: string; at: [number, number]; rot?: number }>;
    roads: Array<{ road: string; d: string }>;
    notes: Array<{ id: string; at: [number, number]; right: boolean;
                   lines: Array<{ hand: "stranger" | "company"; text: string[]; struck?: "stranger" | "company" }> }>;
    drawings: Array<{ id: string; src: string; at: [number, number]; hand: "stranger" | "company"; caption?: string[];
                      over?: string; mark?: boolean }>;   // the note it strikes; stands in place of its place's sign
  }>;
  fresh: string[];                          // company lines this seat sees for the first time this session
}
```

**Rules,** each one a test can check:

1. **Only what has been told.** The table keeps a *told-through* mark per seat: the highest engine event seq in a narrated part that has reached that seat. A company line, and the drawing or strike it brings, is in the seat's map only when its deed's `deed_remembered` event (DM view) is at or below that mark.
   - Any narration may end, yet the deed's outcome can still be untold. A fight's end, for example, is held back for the `combat_over` wake while the turns before it are narrated (`narrateNew`, `game/src/table/loop.ts`). That deed waits for the `combat_over` narration.
   - When a narrated part reaches the seat, the table rebuilds the seat's map and sends it if anything changed.
   - A seat that attaches gets the map at its told-through mark, never the world view's latest, so a reconnect shows nothing untold (row 3).
2. **`fresh`.** A line is fresh when this map holds it and the last map sent to this seat in this session did not. Nothing is fresh when a seat attaches or a game loads.
3. **Never stored** (0104 rule 7). Nothing about the map is saved. A window remembers which lines it has animated until it reloads.
4. **Gated drawings.** `src` is `/map/drawings/<id>.webp`, which the table serves only for ids in that seat's last `map` (row 1). The bases are public.
5. **One language** (0067). Words and anchors come in the seat's language only.

## 6. On the screen (questions 5 and 6)

### 6.1 Phone and Mac

- **The opening view.** The map opens, by the button or the swipe, on the sheet named in `open`, zoomed so the sheet's height fills the layer, centred on the mark.
  - On a 390 x 844 pt phone the layer is about 640 pt tall, so the Wend opens about 1100 pt wide, at 0.4 pt per sheet pixel. The pencil (42 sheet px) then sets at about 17 pt and the ink at about 14 pt.
  - Pinch runs from the whole sheet up to 2 device pixels per sheet pixel; drag pans. On the Mac, pinch on the trackpad and scroll to pan.
  - No new dependency.
- **Raster under vector.** At the opening zoom a 3x phone shows about 1.2 device pixels per sheet pixel. The letters stay sharp, and the hachures soften when zoomed further. A 2x bake costs about 4x the bytes, so it waits for row 6.
- **The switch.** Two tabs at the top of the layer, the open one marked. Never one line with a dot between the names: Vera read that as one long title.
- **The legend.** It stays at the layer's foot, each line in its own hand.
  - It is Vera's "I'd want to know beforehand that the map will remember it". She told the hands apart by their shape, not their colour.
  - A dot shows on «Карта» from the start of a game until the layer is first opened, so the legend comes before the first deed.
- **A new company line.** A dot on «Карта», and one story line after the narration, with «Показать».
  - «Показать» opens the layer at the note: the strike draws through the pencil and the ink fades in, in 600 ms, once per window.
  - Under Reduce Motion they simply appear.
  - A discovery gets the dot only.

### 6.2 Languages and themes

- **Languages.** The base has no letters. The overlay is lettered in the seat's language, at that language's anchors.
- **Themes** (open, §10.5). The sheet is a sheet of paper: cream, ruled, folded, the relief in pencil hatching and the words by hand. Proposed: it stays paper in both themes, as a picture does. Under dark it dims to 85% on the page's dark ground, and the mark takes the dark accent. One bake serves both.

### 6.3 Player-facing lines (for Vera; English first)

| Where | English | Russian |
|---|---|---|
| Button | Map | Карта |
| Switch (two tabs) | Around Wendford / The Wend Valley | Окрестности Вендфорда / Долина Венда |
| Legend, in pencil | Pencil: the Dead Man's notes. | Карандаш — заметки Мертвеца. |
| Legend, in ink | Ink: ours, for what we did and found out. | Чернила — наши: что сделали и что узнали. |
| Legend, by the mark | We are here. | Мы здесь. |
| Story line | New ink on the map. | На карте новая пометка. |
| Its button | Show | Показать |
| Closing the layer | Close | Закрыть |

Zoya's words (§12). "The Dead Man" is a nickname, not a name: the same word as his own mark and the glossary's «Мертвец». The legend opens the question "who was the Dead Man?" in the first minute. Fair in Wend answers nothing and the Narrator must not make an answer up; The Way Back's Gwyn cards pay it. "We wrote" was dropped: it has the human's character writing words the human never wrote.

## 7. Failure

| What fails | What the player sees | What we do |
|---|---|---|
| A stale layout, or an id with no position | nothing; the build does not pass | `pack:check` names the id |
| A drawing's file is missing | its caption alone | `pack:check` names the file |
| A base fails to load | the overlay on plain paper | nothing |
| The Narrator never tells the outcome | the line waits until a told part covers its deed's event, which may be never | a trace finds a deed with no line shown (0104, Revisit) |
| A pack with no world memory | no «Карта» button and no third page | none today: Fair in Wend and The Way Back run campaigns, the Mill a site (0075) |

## 8. Out

- **Nobody has asked for these yet:**
  - the route walked;
  - miles drawn on roads (`/map` and `reach` give them as text);
  - travel by tapping the map;
  - a place's card on a tap.
- **The terminal's `/map`** stays as it is. The player agents read the notes in their world view (0104).
- **Later:**
  - painted miniatures;
  - a 2x base;
  - a second world's sheets;
  - a lie in the stranger's hand: only with «Камень A» and the card that says why he lied (0104 rule 4, L4).

## 9. Risk

**The risk most likely to sink it is legibility on the phone.** Vera skimmed the bridge stack on a full-size picture ("strike on strike, ink over pencil").

**The cheapest test comes before PR 4.** Take a crop of `out/wend-region-working-notes-signs-deeds-{en,ru}-k0.043.png` around the bridge at the opening zoom, the sheet's height in the 640 pt layer of a 390 x 844 pt phone, and send it to Stas's iPhone. Sent 2026-11-28, light and dark (`worlds/wend/mapgen/out/phone/` in the project files): the Russian stack fits the width, small; the ink line nearly sits on the pencil strike above it. If it fails there, the fix is Zoya's shorter lines or a larger hand, not code.

**The second risk is the swipe against the pan.** A player who drags the sheet and lands on «Где все» instead loses the map. The pager takes a swipe only at the sheet's edge or from the screen's edge (§3), and row 5 tests both.

## 10. Decisions (Stas, 2026-11-28)

Stas merged this page as proposed (table #533) and then answered in the thread, 2026-11-28 20:03Z. Items he did not remark on stand as proposed.

1. **How the map is drawn:** a baked base with no letters, and an overlay the client draws from the seat's `map` (decision 0106, C). As proposed.
2. **Where it sits:** both. Stas: «Я хочу и свайп и кнопке». The «Карта» button beside «Люди» («Лист» goes, §3), and the third page of the swipe after «Где все» (§3). It is still not reached by zooming «Где все».
3. **Which sheet opens:** the one with the party's mark, the area sheet first, at the sheet's height, centred on the mark. As proposed.
4. **How a new line is noticed:** a dot on «Карта» and one story line after the narration, with «Показать». As proposed. With the swipe, the dot stands on the button only; the page dots do not carry it.
5. **Dark theme: open.** Stas asked what the paper is (§6.2 now says). The two ways:
   - a. the light sheet dimmed to 85% on the dark ground. One bake, as the pictures do. Recommended;
   - b. a dark sheet: dark paper, light lines. A second bake per sheet, and both hands recoloured.
6. **Two more faces,** Bad Script and Caveat (OFL), for the map's hands only: **first into the design guide** «Fine Print» (https://claude.ai/artifact/4JAabAo9XsvNAPPzVgKMsB), where Stas looks at them. Only then do they go into the page, and 0098 widens. Stas picked them there and swapped them (2026-11-28: «bedscript для мертвеца и caveat для партии»): the Dead Man writes in Bad Script, the company in Caveat. Bad Script has tall letters, so the pencil is set smaller than the ink (33.6 against 39.5 sheet px) and still reads as the larger hand. The page ships both files itself: in the Claude app a page's Google Fonts did not load.
7. **The generator lives in the repo,** `tools/mapgen/` (Stas: «Генератор сохраняем в repo»). It moves in PR 2 with its inputs (§5.1). The coast study stays in the project files until the coast changes again.
8. **MAP-40 joins this milestone:** yes. §2's rows join the milestone's exit, row 7 runs inside AGT-160's runs, and the milestone's "no contract change" line gains its one exception, 0104's notes in the world view (PR 1).
9. **The first client: open.** Stas asked which other options there are:
   - a. the page (`game/src/page/`), which nat20-app loads (0105). One build for the iPhone, the Mac and a browser; Playwright tests with no model; no Swift. Recommended: the swipe from the story through «Где все» to «Карта» stays inside one page;
   - b. native SwiftUI in nat20-app: the base in a zoomable view, the overlay drawn in Swift. Native pinch and inertia; but the story and «Где все» stay in the page, so the swipe crosses from the page to Swift, `SeatMap` is written again by hand in Swift (there is no Swift codegen), and tests need a Mac or a simulator;
   - c. both at once: Swift draws the sheet and the page draws the overlay over it. Two coordinate systems kept in step; worse than either;
   - d. the table bakes the whole sheet per state (0106 D) and any client shows a picture. Chromium at the table during play, seconds per redraw, a picture per language, no draw-in.

## 11. PRs

In order, one concern each. Rows and sizes are Yan's.

1. **`table:` Margin notes in the world view** (0104's contract).
   - Before: the notes live only in the project files.
   - After: `worlds/wend/margin-notes.json` exists. A party seat's `world.notes` holds the notes that show, with id, hand, lines and `struck`, never `when` or `check`; the DM's view holds them all.
   - How: in Rule 1's order (crate, `protocol.md`, a fixture, CHANGELOG, `npm run gen`), then the world reader and `projection.rs`, the visibility scan's two cases, and 0104's `pack check` rules.
2. **`table:` The map's sheets and their generator.** Beside PR 1.
   - Before: the generator, the bases, positions, drawings and hands live only in the project files.
   - After: `tools/mapgen/` with its inputs and `npm run map:bake` (§5.1); `worlds/wend/sheets/`; the two fonts with `OFL.txt` once Stas has accepted them in the design guide (§10.6), plus Rule 7's OFL line unless CON-28 has added it.
   - How: the move first, proven by a bake from the checkout that lays out every note and name where the frozen layouts put them and matches the project files' sheets by eye; then the bake's new mode, `pack:check` rows 2 and 4, and Zoya's look at the bases. If the move outgrows one PR, it goes first on its own.
3. **`table:` The seat's map.** On PRs 1 and 2.
   - Before: the seat carries `road` and no map.
   - After: `seat-map.ts` builds `SeatMap`, sent after narration and on attach, with `fresh` and the gated drawing route.
   - How: unit tests for rows 1 and 3, with a scripted DM.
4. **`table:` «Карта» on the page.** On PR 3 and CON-28.
   - Before: no map on the page.
   - After: the button and the third swipe page (CON-30's pager takes a third page and three dots), the overlay as SVG (the drawing half of `notes.ts`, moved), pinch and pan with the pager at the sheet's edge, the switch, the legend, the dot, «Показать», the draw-in and the themes. If Stas picks another client (§10.9), this PR moves to that client.
   - How: Playwright WebKit (row 5) and the tour pictures; Vera (row 8); Stas on his iPhone (row 6).

Row 7 then runs inside AGT-160's runs.

## 12. Read by

**Zoya Katz, board check** (this page and 0106 among her files), 2026-11-28, verbatim:

> Board: no row broken. The page adds no setup and one carrier, the legend for `owner_mark`. Four fixes are named: the roads list from `map.json`, plus the EN switch, the legend and the story line. Open rows unchanged: «Камень A» (death, money, L4, old channel) and the lit fire ring.

Her four fixes are in (§2 row 2, §4, §6.3). So is what she says the design must carry:
- the drawings' `over` and `mark` (§4, §5.2);
- the lie that ships only with «Камень A» (§8);
- the Dead Man question the legend opens (§6.3).

Her closing note: "Hollin Hills labels land. My lettering amendment needs that clause, and Stas decides it."

**Vera, first read** (the lines as Lev drafted them, with two rendered sheets), verbatim extracts:

> Would I find it myself: yes. «Карта» sits next to «Лист» and «Люди», and it's a plain word.
> Do I understand from the legend, before anything happens, that the map will remember what we did: no. "When we learn otherwise" promises corrections, not a record.
> «Мы сделали запись на карте.» This sounds like a clerk at a counter.
> «Окрестности Вендфорда · Долина Венда». "Is the dot a separator, or one long title?"
> On a phone I would have to zoom in to tell the two apart. [the bridge stack]

Vera read the bar with «Лист» in it. «Лист» has since gone to the hero's portrait (§3), so the button stands beside «Люди» alone; her test of the bar is owed again with the client's real bar (MAP-40, PR 4).

These led to the legend, story-line and tab changes above. The bridge stack on a phone stays row 6 and §9's cheap test.

**Vera, second read** (Zoya's lines, no pictures), verbatim extracts:

> Will the map keep what we do? Yes, from the legend alone, before anything happens. "Ink: ours, for what we did" says it directly. One doubt: does it keep things after I close the app?
> Does "New ink on the map" make me want to press Show? Yes. It feels like someone has written something down for me, and I want to see what they wrote and in which handwriting.
> The only snag for my ear is «На карте свежие чернила». The ink is not quite "fresh" in Russian. I would expect «новая запись» or «свежая пометка».

The Russian story line is now «На карте новая пометка.». Her doubt about closing the app is answered by 0104 rule 7: the sheet is rebuilt from deeds on every load, so nothing is lost. The legend promises no more than that.

## 13. Sources

- **Project files**, `worlds/wend/mapgen/`:
  - `working.ts`, `notes.ts`, `glyphs.ts`, `views.json`, `render-signs.sh`;
  - `notes/{margin-notes,doodles,place-names}.json`, `fonts/`;
  - `out/*-working-notes-signs*.jpg`, `out/*-notes-layout-signs-*.json`, `out/doodles/`;
  - Lev's `notes/lev-margin-notes-2026-11-28.md` and `lev-projection-2026-11-28.md`; Vera's `notes/vera-stranger-map-2026-11-28.md`.
- **Decisions:** 0067, 0075, 0098, 0102, 0104, 0105.
- **In the repo:**
  - `docs/design/registries-and-picture-book-design.md` §6.4;
  - the world rows of `contract/protocol.md`'s visibility table;
  - `game/src/table/seat-data.ts` and `words.ts`.
