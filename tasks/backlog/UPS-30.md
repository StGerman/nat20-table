---
type: Task
id: UPS-30
title: "Fork advisories red since 2026-12-07: serde yanked, serde_json RUSTSEC"
pri: P0
dest: Fork
size: XS
state: partial
area: "11. Repo split and contract pipeline (system design, 2026-10-16)"
---

The fork's daily `advisories` job on `demo` has been red since 2026-12-07. `Cargo.lock` holds serde, serde_core and serde_derive 1.0.229 (yanked), serde_json 1.0.154 (RUSTSEC-2026-0649, RUSTSEC-2026-0650) and pin-project-lite 0.2.17 (yanked). The table side was fixed in UPS-28 and UPS-29.

## Status

Partial: core #96 bumps all five, lockfile only; `cargo deny --all-features --exclude nat20_gui check` is clean and `cargo test --locked -p nat20_core` is green. Done when core #96 merges into `demo`.
