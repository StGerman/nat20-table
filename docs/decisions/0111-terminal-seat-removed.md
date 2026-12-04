# 0111. The terminal seat leaves the table; the human plays in the page only

- **Status:** Proposed
- **Date:** 2026-12-04
- **Decided by:** Stas, in the thread "Simplify nat20-table before variant 4b" (2026-12-03 23:33Z): «Терминальный UI - удаляем». Accepted on merge.

## Context

Since decision 0105 the human plays on the iPhone, in the Fine Print app, which loads the page the table serves. The terminal seat (`--seat ink`, an Ink app: decisions 0054, 0055) was kept for `play:exit`, the demo profile and `play:card` with a person. It was about 2,900 lines in `game/src/ui/` plus its tests, and the web seat ran a headless copy of it only to write `seat.jsonl`.

## Options

### A. Keep the terminal seat beside the page
- Pro: a run with no browser and no phone; Remote Control still cannot drive it either way.
- Con: two human seats to keep in step, every seat change made twice, Ink and its tests in the build.

### B. Remove it; the page is the only human seat
- Pro: one human seat. `seat.jsonl` comes from a small `SeatRecord` with the same ordering rules.
- Con: playing on the Mac needs `npm run page:build` and a browser window; the terminal pick screen and the end screen with ticking checks go.

## Decision

B. The page already plays every scene the terminal did, and the phone is the target.

## Consequences

- `--seat` takes `scripted`, `web` or `ai`. `play:exit`, the demo profile and `play:card` with a person use `--seat web`; `--verbose` and the terminal preflight check go.
- The party is picked by `--play`, `--roster`, `--new-party` and `--replay-journey`; the terminal's "continue or new party" screen goes.
- `seat.jsonl` is written by `game/src/seat-wire/seat-record.ts`: others' engine lines wait for their narration, the human's own show at once, held lines show before an options list, a reaction, a question, the end or an ask, and a repeated options list is drawn once.
- Supersedes the terminal parts of 0054 and 0055. AGT-76 (flaky Ink seat tests) is `wont-do`.

## Revisit when

A run has to be played where no browser can open, and the scripted seat is not enough.
