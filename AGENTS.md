# AGENTS.md

Read `CLAUDE.md` for shared project rules, the architecture, commands and pointers to accepted decisions. This file adds Codex-specific review guidance; it does not replace or override those project rules.

## Code Review Rules

- Flag violations of the contract-first boundary: changed wire semantics without matching fixtures, codegen or compatibility checks; direct `nat20_core` imports outside the adapter; engine rules reimplemented in agents or clients.
- Flag regressions in turn ordering, event visibility, private information isolation, session/roll identity, idempotency, retries, persistence and replay, especially when the engine and narrator disagree.
- Flag changes that break player agency, let an AI take the human's turn, or contradict an accepted design or story contract; use concrete code or content evidence and distinguish design tradeoffs from defects.
- Flag mismatched pinned core/studio versions, generated edits, missing regression tests for behavior changes, secret/credential leakage and CI/gate bypasses. Do not report merely stylistic findings.
