# 0137. No required code review before merge

- **Status:** Accepted; supersedes [0125](0125-auto-merge-behind-green-review.md) in part (the `green-review` check and the per-PR `/code-review high`) and [0133](0133-one-lgtm-holds-for-the-pr.md) in part (the 🟢 carry-over); superseded in part by [0173](0173-stas-reads-a-design-before-or-after-it-merges.md) (a design path no longer waits for `/lgtm`)
- **Date:** 2026-12-12
- **Decided by:** Stas (project chat, 2026-12-12 18:37Z: «Отменям правило по code-review»; «вообще перестань его делать без запроса»)

## Context

Under 0125 every PR needed a `/code-review high` verdict starting 🟢 on its current head, and the required check `green-review` held the merge until then; 0133 let that 🟢 carry over a merge of the base. On 2026-12-12 one gate PR went through four review rounds and three re-asks of `/lgtm`, and Stas called the rule off.

## Options

### A. Keep `green-review` required (0125, 0133)
- Pro: every merged diff had a review pass.
- Con: a review round per push, re-runs of the gate after each verdict, and a stalled PR whenever a review is late.

### B. No required review; `ci-ok` and `stas-gate` only
- Pro: a code PR merges on green CI; design paths still wait for Stas's `/lgtm`.
- Con: code lands with no reviewer unless the thread chooses to run one; correctness rests on CI and tests alone.

## Decision

B. `green-review` leaves `merge-gate.yml` and the rulesets of nat20-table, nat20-app and the fork. No `/code-review` runs unless Stas asks for one; a Copilot round stays optional; findings either raises are still fixed or answered. `stas-gate` is unchanged, including its hold after five 🟠 verdicts when reviews are posted.

## Consequences

- Required checks: `ci-ok` and `stas-gate` in all three repos.
- CLAUDE.md Rule 8 and design §5.3 lose the review requirement; app's CLAUDE.md and brief follow.
- A thread turns on auto-merge once `ci-ok` is green.

## Revisit when

A merged code PR breaks `main` or a run in a way a review pass would have caught.

## Sources

- Thread "Auto-approve code PRs without Stas"; decisions 0125, 0126, 0133.
