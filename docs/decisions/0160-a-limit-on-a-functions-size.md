# 0160. CI limits the size of a Rust function

- **Status:** Proposed
- **Date:** 2026-12-25
- **Decided by:** open. Stas asked how to enforce KISS in the code (thread "Improve Codex review rules", 2026-12-25 20:10Z); Claude proposes C.

## Context

nat20-app's SwiftLint fails a function over 40 lines or a cyclomatic complexity of 12 (Stas, 2026-11-28). This repo has only clippy's default lints, and none of them limits a function's length or complexity. On `main` at 0f63e34d, tests included, 84 functions are over 100 lines, the longest 617 (`adapter/events.rs`), and 13 of those are also over clippy's cognitive complexity of 25.

A linter sees size, not needless abstraction. That half is the reviewer's: "Keep it simple" in `AGENTS.md` (table #939).

## Options

### A. No limit, the reviewer only
- Pro: nothing to maintain.
- Con: depends on a model noticing each time, and big functions grow a few lines per PR.

### B. The app's limits (40 lines) here too
- Pro: one rule in both repos.
- Con: over 300 functions outside tests are above it today, so the exceptions would drown the rule.

### C. 100 lines and a cognitive complexity of 25, clippy's defaults, with today's functions marked (chosen)
- Pro: a new function over a limit fails `rust-lint`. A marked one carries `#[expect]`, which itself fails once the function fits, so the list only shrinks.
- Con: a marked function may still grow. Splitting a long, flat `match` just to pass can make it harder to read; there an `#[expect]` with its own reason is right.

## Decision

C, as `[workspace.lints.clippy]` in the root `Cargo.toml`, which every crate inherits. No function is rewritten for it now: one is shortened when a PR works on it anyway.

## Consequences

- `cargo clippy ... -- -D warnings`, the command already in `CLAUDE.md` and CI, checks the limits.
- `cognitive_complexity` is in clippy's `nursery` group, so a toolchain bump may change what it counts.

## Revisit when

New `#[expect]`s for these lints show up in most PRs (the limit is wrong), or few marked functions are left (lower it towards the app's).
