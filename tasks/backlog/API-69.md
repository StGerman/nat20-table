---
type: Task
id: API-69
title: "Foes the Narrator dresses and fills: `dress`, pocket things, and taking the dressed piece"
pri: P2
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Decision 0114 lets the Narrator put one worn piece on a nameless foe; Stas then widened it (nat20-app `docs/inventory-design.md`, merged as nat20-app #53): the Narrator also fills a foe's pockets, and `loot` takes what the Narrator put there and on it. Today `place_creature`'s `carries` takes only the pack's list, `CarriedItem` is a registry id, and `loot` never moves worn gear (protocol §4.9).

Done, contract first (Rule 1): `dress{handle, slot, name}` and its `dressed` event (0114's PR 2, `docs/design/foe-clothing-design.md` §3.2); pocket things from the Narrator on `place_creature`, with no effect and no value, never coin, a potion, a key or a weapon; `loot` moving the pockets and the piece the Narrator put on, never a stat block's weapons or armour; the DM's tools for both; a decision record that amends 0114 and 0035 (protocol §4.10). Lowest layer: a test with no model (fixture replay).

## Status

todo. Written 2026-12-10 from nat20-app `docs/inventory-design.md` §9 PR 1 and `docs/design/foe-clothing-design.md` §7 PR 2. First check 0114 §4's core row: whether core can hold a worn piece that is not a registry record, or the pool becomes overlay items. The contract and server are Rust and not frozen; the DM's tool (`game/src/agents/`, frozen from CON-53) and the seat's name (`game/src/seat-wire/`, frozen since CON-49) land in TS before their freeze or in their Rust twins (`tasks/rust-table/milestone.md`, Freeze).
