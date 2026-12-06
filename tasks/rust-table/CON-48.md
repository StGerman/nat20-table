---
type: Task
id: CON-48
title: "B2: the seat and relay wires get a contract crate, and the app's Swift wire types are generated"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

The seat wire's types are zod in `game/src/seat-wire/schema.ts`, with `TableEvent` and `HumanPrompt` untyped (`looseObject`), and nat20-app writes `SeatMessage.swift` by hand against the hash. Done: `crates/nat20-seat-contract` (serde + schemars, a doc comment on every type and field, `WIRE_VERSION`, hash; may depend on `nat20-api-contract` and nothing else of ours, under `contract-pure`); the schema bundle and hash generated and committed; TS types for the table and `Wire.generated.swift` for the app generated from it (an emitter in `xtask gen` or `typeshare` after `cargo deny`); the wire's values unchanged, checked against the 7 recorded seat tapes by design §7.2. One `table:` PR and one `app:` PR.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B2), decision 0118. Price: about 2,300 lines, 2 PRs, 2 to 3 thread-days, 1.2 h review.
