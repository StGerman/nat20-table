---
type: Task
id: UPS-28
title: "Advisories red on 2026-12-07: serde_json RUSTSEC-2026-0649 and RUSTSEC-2026-0650"
pri: P0
dest: Ours
size: XS
state: done
area: "11. Repo split and contract pipeline (system design, 2026-10-16)"
---

The daily `advisories` job went red on main (61274d8) on 2026-12-07 at 19:44Z. `serde_json` 1.0.154 in `Cargo.lock` is affected by RUSTSEC-2026-0649 and RUSTSEC-2026-0650. Both are fixed in 1.0.157. As a security update, it skips the Dependabot cooldown and merges within 48 hours (Rule 9).

## Status

Done: `serde_json` 1.0.157 (`cargo update -p serde_json`), lockfile only. `cargo deny check` is clean.
