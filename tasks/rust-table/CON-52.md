---
type: Task
id: CON-52
title: "B6: packs, text scenes and pack check in Rust"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `game/src/pack/` in Rust (packs, text scenes, place records and pick, campaign, chapter drawing); `cargo xtask pack check|places|schema` gives the same results as `npm run pack:*` on every pack on main. Freezes `game/src/pack/`.

## Status

partial. PR 1 (2026-12-11): `nat20_table::pack` reads a pack as `game/src/pack/` does: the skeleton (unknown fields refused, the schema's rules after), text scenes from their YAML headers, the world's people, the campaign, the world's Russian names, the cards' Russian words, rule N2 (`roster_problems`) and the whole pack as the Narrator's prompt text. `cargo run -p xtask -- pack dump` prints it, and `game/test/pack-parity.test.ts` holds it against the TS reading on every pack in `scenarios/`, key order included. PR 2: `pack check`, `pack places`, place records and pick, chapter drawing, the schema. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B6), decision 0118. Price: about 4,200 lines, 2 PRs, 3 to 4 thread-days, 2.1 h review.
