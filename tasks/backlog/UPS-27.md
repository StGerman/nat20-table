---
type: Task
id: UPS-27
title: "Advisories red on 2026-12-03: yanked pin-project-lite and critical cross-spawn"
pri: P0
dest: Ours
size: XS
state: done
area: "11. Repo split and contract pipeline (system design, 2026-10-16)"
---

The `advisories` job went red on main and every open PR on 2026-12-03: `pin-project-lite` 0.2.17 in `Cargo.lock` was yanked (through `futures-util`, `tracing` and `nat20_core`'s `rhai`). The same day Dependabot alert 9 flagged `cross-spawn` 7.0.6 in `package-lock.json` as critical (GHSA-ghv9-86vm-4v8m, command injection on Windows when spawning batch files; reached through `@anthropic-ai/claude-agent-sdk` → `@modelcontextprotocol/sdk`).

## Status

Done: `pin-project-lite` 0.2.19 (`cargo update -p pin-project-lite`) and `cross-spawn` 7.1.2 in the lockfiles only; `cargo deny check` and `npm audit` clean.
