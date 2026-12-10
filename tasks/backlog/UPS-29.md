---
type: Task
id: UPS-29
title: "Advisories red on 2026-12-10: serde 1.0.229 yanked"
pri: P0
dest: Ours
size: XS
state: done
area: "11. Repo split and contract pipeline (system design, 2026-10-16)"
---

The daily `advisories` job went red on main (5e8e848) on 2026-12-10 because `serde` 1.0.229 in `Cargo.lock` was yanked from crates.io. `serde_core` and `serde_derive` are on the same release.

## Status

Done: `serde`, `serde_core` and `serde_derive` 1.0.230 (`cargo update -p serde -p serde_derive`), lockfile only. `cargo deny check` is clean.
