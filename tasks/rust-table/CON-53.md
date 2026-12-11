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

partial. In Rust, each held to the TS by its own `game/test/<name>-parity.test.ts` over `cargo run -p xtask -- <name>`: the seat's words (`words`), the seat's lines of engine events and its names (`seat_lines`), the table's small rules (`floor`, `mentions`, `reactions`, `fallen`, `fight_words`, `guide`), the text views an agent reads (`view`, `seat_views`), the seat's data (`situation`, `seat_data`, `seat_map`), the human's numbered decisions (`choices`), the text guards (`guards`), the table's state and transcript (`state`, `transcript`), shared by a game's tasks behind one lock as design §7.4 lays out, and the agents' tools (`tools`: the DM's, and an AI player's in its own, hand and bark wakes) over a game's engine (`engine`), held to the TS by seeded walks of tool calls on a real engine in both (`tools-parity.test.ts`). JavaScript's meaning is kept where Rust's differs (`\s`, `\d`, case folding, lookarounds, UTF-16 lengths, `localeCompare`). The frozen page's own code (its labels, `asTold`, the name spans, the person card, `/кто`) stays in TS. Left: each tool's name, description and parameter schema as the model sees them, and the checks of the model's arguments (`agents/dm.ts`, `agents/player.ts`), which come with the agents' sessions in CON-54. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B7), decision 0118. Price: about 10,200 lines, 4 PRs (now 8), 7 to 9 thread-days, 5.1 h review.
