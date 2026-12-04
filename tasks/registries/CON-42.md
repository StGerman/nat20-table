---
type: Task
id: CON-42
title: "The table writes golden screens for the app, resumes without loss, and serves art behind the seat's token"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #15 §5.2, §6.1, §7 and §10 (PR 1), #13 §4 and §5; decision 0113 (table #569). After CON-40.

Done means:
- `resume` is lossless: `WebSeat` keeps each `unnarrated` and each `ask` in its replay log in the order sent and replays them in place, so a screen rebuilt from `seq` 0 equals the screen built live.
- `hello` carries the table's last event `seq` at connect (optional), the app's catch-up mark.
- The lens, label and sheet rules move out of `page/app.ts` into a pure module the page and the script share.
- `npm run screens:golden` replays each tape (a `seat-wire.jsonl` plus page action lines) through `reduce`, `chromeOf` and that module and writes `game/test/goldens/<tape>.screens.jsonl` at checkpoints (every `ask`, every `unnarrated`, the end, named cut points), canonical JSON; `goldens/words.json` (the words the reducer reads) and `goldens/wire.json` (`WIRE_VERSION`, `WIRE_HASH`). Tapes: `green`, `yard`, `night-wolves-ru`, `the-way-back-ru` and `page-wires.ts`'s narrated fight.
- `npm run screens:check` in the `ts` job.
- `WIRE_HASH` covers event and prompt bodies, not only `{kind}`.
- `GET /art/<path>` with `Authorization: Bearer <seat token>`, served only once this seat's data has named the file (a portrait once met, a map piece once told); `ETag`.
- `DEPRECATED(CON-38)` comes off `chromeOf` and `game/test/page-chrome.test.ts` (the script reads them) and goes onto the page's `app=fineprint` mode.

Check: live equals resumed, from 0 and from each checkpoint, on every tape; the goldens are fresh; a guessed or not-yet-named art path gets nothing, and the seat's token in a URL is refused: test, no model.

## Status

partial. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design).
Landing in three stacked `table:` PRs, one concern each. PR 1 of 3 (2026-12-04): lossless `resume` (`SeatLog` keeps each `ask` and `unnarrated` in place, `WebSeat` replays from it) and `hello.seq`; `game/test/seat-resume.test.ts` checks live equals resumed from 0 and from every ask and `unnarrated` on all five tapes (`game/test/tapes.ts`), and fails on the old resume for four of them. PR 2 of 3 (2026-12-04): `game/src/page/screen.ts` (lens, the yard's labels, «Лист»; the page draws from it), `npm run screens:golden` / `screens:check` (`game/test/goldens.ts`, in the `ts` job) writing `game/test/goldens/` (five tapes with their `hello` and page actions, screens at checkpoints with the story and rolls as deltas, `words.json` with word functions as templates, `wire.json`), `WIRE_HASH` over the body types' declarations and the engine schema hash, and the `DEPRECATED(CON-38)` mark moved from `chromeOf` to `app=fineprint`. Still owed: the art route (PR 3).
