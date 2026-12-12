# 0133. One /lgtm holds for the whole PR

- **Status:** Accepted; supersedes [0126](0126-lgtm-comment-instead-of-label.md) in part (a `/lgtm` older than the last push or base change no longer counted)
- **Date:** 2026-12-12
- **Decided by:** Stas (project chat, 2026-12-12 17:17Z: «А можно не lgtm каждый раз одного достаточно даже если после этого пришли новые коммиты»)

## Context

Under 0126, `stas-gate` counted a `/lgtm` only if it was posted after the PR's head was pushed and after its base last changed. A held PR (design path or five 🟠) that took one more fix after Stas read it, or that was rebased after a lower stacked PR merged, needed a second `/lgtm`. Stas reads designs, not code, and found the repeat a chore.

## Options

### A. Fresh `/lgtm` after each push (0126 as it stood)
- Pro: Stas sees exactly what merges.
- Con: every review fix and every rebase of a held PR costs him another comment.

### B. One `/lgtm` holds for the PR's life
- Pro: one comment per PR; fixes and rebases after it merge on 🟢 alone.
- Con: a commit pushed after his `/lgtm` reaches the default branch without his eyes, design paths included, usually minutes after its 🟢, before he could read about it. Only `green-review` (a 🟢 on the current head) and `ci-ok` still check each push.

## Decision

B. Any unedited `/lgtm` of Stas's own in the PR's conversation passes `stas-gate` for good; to take it back he edits or deletes every one on the PR. Only his own comment written in GitHub counts. `green-review` and `ci-ok` stay per head. The five-🟠 hold is a different question (should these rounds go on?), so only a `/lgtm` posted after the fifth 🟠 lifts it.

## Consequences

- `merge-gate.yml` drops the head, push and base-change times from `stas-gate` in nat20-table, nat20-app and the fork.
- A thread that pushes to a held PR after his `/lgtm` says in the PR what changed. That note is for the record: the PR usually merges on its 🟢 before he reads it.
- The gate runs from the base branch, and a re-run keeps its run's workflow file. A PR stacked on a branch cut before this merged keeps the old rule until its base branch has main's `merge-gate.yml`. A PR on main whose last gate run predates this needs a fresh run (a push, or a title or body edit) before one older `/lgtm` counts.
- Accepted with it: a `/lgtm` posted for five 🟠 on a code-only PR also lifts a design hold that a later push or base change brings; and one `/lgtm` after the fifth 🟠 lets any number of further rounds go on. Both follow from "one is enough"; the gate does not track why a `/lgtm` was given.
- CLAUDE.md Rule 8 and design §5.3 say one `/lgtm` holds.

## Revisit when

A change Stas did not see lands on a design path after his `/lgtm` and he wants it back.

## Sources

- Thread "Auto-approve code PRs without Stas"; decisions 0125, 0126.
