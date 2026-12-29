# 0173. Stas reads a design before or after it merges

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Stas (project chat, 2026-12-29 18:55Z: «Оставь как есть мой lgtm может быть и постфактум»), against Claude's recommendation to bring the wait back
- **Supersedes in part:** [0126](0126-lgtm-comment-instead-of-label.md) and [0137](0137-no-required-code-review.md), where a PR on a design path waits for his `/lgtm`

## Context

Since table #940 (2026-12-25) `stas-gate` passes a PR of Stas's account, which every thread's PR is, once Codex has reviewed its exact head with no findings and `ci-ok` is green. The design paths are no exception there, while CLAUDE.md Rule 8 went on saying that they wait for his `/lgtm`. On 2026-12-29 table #1123 (a design) and table #1125 (a decision) merged with no `/lgtm`, and Stas was asked which of the two holds.

## Options

### A. The gate stays as it is; his `/lgtm` on a design may come after the merge (chosen)
- Pro: no thread waits hours for a comment, and nothing in the gate changes.
- Con: a design can stand on `main` before he has read it, and undoing it takes another PR.

### B. A PR on a design path waits for his `/lgtm` again
- Pro: nothing about the design lands unread.
- Con: each such PR stops until he is back.

## Decision

A. `docs/design/`, `docs/decisions/` and `docs/scope/` merge like code, on a clean Codex review and `ci-ok`. `CLAUDE.md`, `AGENTS.md`, `.claude/` and the workflow files still wait for his `/lgtm` first, because a PR may not approve a change to its own review rules.

## Consequences

- A merge doesn't accept a design: a `Proposed` document stays `Proposed` until Stas's `/lgtm` or his word in a thread, before the merge or after it.
- A thread that needs his answer before the text lands leaves auto-merge off and asks him.
- CLAUDE.md Rule 8 and system design §5.3 say this. `merge-gate.yml` doesn't change.

## Revisit when

A design merged unread has to be undone, or code is built on one he then turns down.

## Sources

- `.github/workflows/merge-gate.yml`; table #940, #1123, #1125
