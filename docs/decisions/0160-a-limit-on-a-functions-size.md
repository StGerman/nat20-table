# 0160. CI limits the size of a Rust function

- **Status:** Accepted
- **Date:** 2026-12-25
- **Decided by:** Stas (thread "Improve Codex review rules", 2026-12-25): structural linters are a must in nat20, nat20-table and nat20-app, and the functions over the limit are split now, not marked as exceptions. The numbers are Claude's proposal.

## Context

nat20-app's SwiftLint fails a function over 40 lines or a cyclomatic complexity of 12 (Stas, 2026-11-28). This repo and the fork had only clippy's default lints, and none of them limits a function's length or complexity. On `main` at 0f63e34d, tests included, 84 functions here were over 100 lines, the longest 617 (`adapter/events.rs`), and 13 of those were also over clippy's cognitive complexity of 25.

A linter sees size, not needless abstraction. That half is the reviewer's: "Keep it simple" in `AGENTS.md` (table #939).

## Options

### A. No limit, the reviewer only
- Pro: nothing to maintain.
- Con: depends on a model noticing each time, and big functions grow a few lines per PR.

### B. The app's limits (40 lines) here too
- Pro: one rule in every repo.
- Con: over 300 functions outside tests are above it today.

### C. 100 lines and a cognitive complexity of 25, today's long functions marked with `#[expect]`
- Pro: no function has to change first.
- Con: a marked function may still grow, and the longest ones, which need the limit most, stay as they are. Stas refused it on table #963.

### D. The same limits with no exceptions (chosen)
- Pro: the rule holds for every function, tests included, and an `#[expect]` or `#[allow]` stands out in review.
- Con: every function over the limit had to be split first (tables #967 to #969, #971, #972, #974 to #976).

## Decision

D, as `[workspace.lints.clippy]` in the root `Cargo.toml`, which every crate inherits. A function that outgrows the limit is split in the PR that makes it outgrow it. It is not marked with `#[expect]` or `#[allow]`, and the limit is not raised for it. The fork gets the same two numbers in its `clippy.toml` (core #247).

## Consequences

- `cargo clippy ... -- -D warnings`, the command already in `CLAUDE.md` and CI, checks the limits.
- `cognitive_complexity` is in clippy's `nursery` group, so a toolchain bump may change what it counts.
- A long, flat table is data: it belongs in a constant or a file, not in a function body.

## Revisit when

PRs split functions only to pass (the limit is too low), or few functions are near it (lower it towards the app's).
