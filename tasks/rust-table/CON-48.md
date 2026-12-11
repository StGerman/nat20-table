---
type: Task
id: CON-48
title: "B2: the seat and relay wires get a contract crate, and the app's Swift wire types are generated"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

The seat wire's types are zod in `game/src/seat-wire/schema.ts`, with `TableEvent` and `HumanPrompt` untyped (`looseObject`), and nat20-app writes `SeatMessage.swift` by hand against the hash. Done: `crates/nat20-seat-contract` (serde + schemars, a doc comment on every type and field, `WIRE_VERSION`, hash; may depend on `nat20-api-contract` and nothing else of ours, under `contract-pure`); the schema bundle and hash generated and committed; TS types for the table and `Wire.generated.swift` for the app generated from it (an emitter in `xtask gen` or `typeshare` after `cargo deny`); the wire's values unchanged, checked against the 7 recorded seat tapes by design §7.2. One `table:` PR and one `app:` PR.

## Status

partial 2026-12-10. PR 1 (this row's first): `TableEvent`, `HumanPrompt` and the data inside them typed in `crates/nat20-seat-contract/src/table.rs`; `tests/tapes.rs` round-trips every event and message of the 7 golden tapes and the seat fixtures (and, by hand, 41 run tapes in nat20-runs and 3 in the project's runs, all but one with the retired `/pause`); the seat server sends the typed values. PR 2: both wires' hashes made from the contract crate by `crates/xtask` (`generated/nat20-seat.wires.json`), TS types generated from it and `game/test/seat-types.ts` keeping the TS table's events inside them. PR 3: the Swift emitter in `xtask gen` writes `generated/Wire.generated.swift`; compiled with Swift 6.2 on Linux, it decodes and re-encodes every event and message of the goldens and 42 run tapes unchanged. Owed: the app's switch to it (`app:` PR). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B2), decision 0118. Price: about 2,300 lines, 2 PRs, 2 to 3 thread-days, 1.2 h review.
