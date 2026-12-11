---
type: Task
id: CON-53
title: "B7: the seat tools, guards, choices, words, seat lines and state in Rust"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `game/src/table/` except the loop (`tools.ts`, `guards.ts`, `choices.ts`, `words.ts`, `seat-lines.ts`, `state.ts`, `seat-data.ts`, `floor.ts`, `types.ts`) in Rust; every tool's name, description and parameter schema equal to today's by design §7.2; a player agent's tools bind `viewer` to its own handle (Rule 3). Freezes `game/src/table/` and `game/src/agents/`.

## Status

partial. PR 1 (2026-12-11): `nat20_table::words` says the seat's words (`words.ts`: the card, the move pick, the road, the run's end, the labels and the panel, why the engine refused a pick, `plural`, `titled`) in both languages; the frozen page's own labels stay in TS. A limit's reset time is said in the computer's time zone with `jiff`. `game/test/words-parity.test.ts` holds every word, every enum value a line is keyed by and each function's branches against `words.ts` (`cargo run -p xtask -- words`). PR 2: `nat20_table::seat_lines` writes each engine event for the seat in both languages (`seat-lines.ts` and the lines of `view.ts` it uses: `yourLine`, `coinPhrase`, `eventLine`) and names creatures, places and things as `SeatNames` does, with `ru/options.json` built in; `game/test/seat-lines-parity.test.ts` holds it on the engine's own events from every conformance fixture (all 56 kinds) and every ledger reason. PR 3: the table's small rules: who takes the floor in a talk round (`floor.ts`), whom a DM line names (`mentions.ts`), who may react in a fight (`reactions.ts`), the fallen allies an AI player could lift (`fallen.ts`), the words a fight's narration repeats (`fight-words.ts`) and the action card's own words (`guide.ts`), each keeping JavaScript's `\s`, case folding and UTF-16 lengths; `game/test/rules-parity.test.ts` holds them on built answers and lines and on every fixture's events and options. PR 4: `nat20_table::view` writes the text an agent reads (`view.ts`: the options, the state in both views, the sheet, the world, the map, which events a seat is told) and `seat_views` `/sheet`, `/where` and `/map` in Russian (`seat-views.ts`); `game/test/views-parity.test.ts` holds them to the character on every state, sheet, listing and world in the fixtures, each world and sheet also turned to reach their other branches. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B7), decision 0118. Price: about 10,200 lines, 4 PRs, 7 to 9 thread-days, 5.1 h review.
