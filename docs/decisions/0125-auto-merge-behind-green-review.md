# 0125. Code PRs merge themselves behind a 🟢 review; design PRs wait for Stas's label

- **Status:** Accepted; supersedes [0083](0083-own-move-any-outcome.md) in part (the single review round) and [0022](0022-ci-shape.md) in part (`ci-ok` as the one required check)
- **Date:** 2026-12-11
- **Decided by:** Stas. Thread "Auto-approve code PRs without Stas": his ask to set up auto-approve (roadmap thread, 2026-12-11 20:17Z, item 3), his card pick «B: автомерж + гейт stas-gate» (20:29Z), his ask to define what 🟢 is and how a PR gets it (20:30Z), his card pick `high` for the review level (20:31Z), and his limit of five review cycles (20:32Z). Claude recommended B and `high`.

## Context

Stas does not read code; only designs and decisions need him (OKR draft, 2026-12-11). Until now every PR waited for him to press merge. Facts checked with the REST API on 2026-12-11:

- The rulesets on the default branch of nat20-table, nat20-app and the fork require one status check, `ci-ok`, and no review. Nothing needs to be approved for a PR to merge.
- Every PR a Claude thread opens is authored by StGerman, because the Claude GitHub App acts for him. Stas cannot approve his own PR, so a required review on design paths would block him too.
- Every call the Claude app makes is marked `performed_via_github_app: claude` (seen on table #706). A label Stas adds in GitHub carries no app.
- The Claude app has no administration permission (branch protection reads return 403), so a thread cannot loosen a ruleset.

## Options

### A. Auto-merge by rule only
- Pro: no setting changes; threads enable auto-merge on code PRs and leave design PRs alone.
- Con: nothing but the rule text holds a design PR back or makes the review happen.

### B. Auto-merge behind two required checks, `green-review` and `stas-gate`
- Pro: GitHub itself holds a PR until the latest verdict on its head is 🟢, and holds a design PR until a person has labelled it `stas-ok`; a push needs a new verdict and a new label.
- Con: one more workflow per repo, two checks Stas adds to each ruleset, and a design PR now takes a label as well as a merge click.

### C. Claude Approvals (`.claude/approvals.yml`) or an approve workflow
- Pro: a product feature with path rules.
- Con: Claude Approvals needs a Team or Enterprise Claude organization and bills a Code Review on every push; the PR author fills a seat by himself, and the author is Stas, so a rule cannot ask for him. An approval by `github-actions[bot]` does not count toward required reviews, and no review is required anyway.

## Decision

B. It is the only option where a design PR cannot merge without Stas and a code PR cannot merge without a 🟢 on the head it merges.

🟢 means, all on the PR's current head: `ci-ok` green; the `/code-review high` skill run on the PR's own diff against its base; every finding, Claude's or Copilot's, fixed or answered; the verdict posted as a PR review whose body starts with 🟢. A push after 🟢 needs `/code-review high` on the new commits and a new verdict. Then the thread that opened the PR turns on auto-merge, once its base is the default branch and it is not a draft. After the fifth 🟠 on a PR, `stas-gate` holds it for his `stas-ok` label as it holds a design PR, and the thread tells him. Work does not stop: the PR only loses auto-merge, and later PRs may stack on it (Stas, 20:33Z).

## Consequences

- The workflow runs only on `pull_request_target`, so the base branch's copy judges a PR; it checks nothing out and runs no code from the PR. A review has no `_target` event, so whoever posts a verdict re-runs all jobs of the PR's latest `merge-gate` run. The gate guards against mistakes, not against a writer who means harm: a PR could add a workflow of its own with jobs of the same names. Rule 8 forbids it, and such a PR changes `.github/`, so the real `stas-gate` holds it for Stas.
- Only reviews from accounts with write access count as verdicts, and only the repository owner's own `stas-ok` counts. A label counts for the head that was pushed before it, so Stas reads the head GitHub shows when he labels. A failed API call fails the gate, never passes it. A `stas-ok` added before the head's push (its first check suite) or before the last base change or force-push is taken off, and a verdict counts only after the last base change or force-push. A PR whose commits are all Dependabot's and signed by GitHub needs no verdict and no label for `.github/`, so Rule 9 merges go on; one with our fixes on it is reviewed like any other. The gate does not tell a breaking bump from a patch: by Rule 9 a thread never turns on auto-merge for one, and Stas merges it.
- Branch protection now requires three checks, not 0022's one (`ci-ok`): design §5.3 says so.

- `.github/workflows/merge-gate.yml` in nat20-table and nat20-app holds the two jobs; the fork gets the same file with `.github/` as its only design path. Stas adds `green-review` and `stas-gate` as required checks in each ruleset after the workflow is on the default branch. The gate runs from the default branch, so an open PR picks it up at its next PR event (a push, an edit or a label) with no merge needed; one with no event stays blocked until it gets one.
- Design paths: in nat20-table `docs/design/`, `docs/decisions/`, `docs/scope/`, `CLAUDE.md`, `.claude/` and `.github/`; in nat20-app `docs/`, `CLAUDE.md`, `.claude/` and `.github/`; in the fork `.github/`. Dependabot's own PRs are exempt from `.github/`, so Rule 9 merges stay with Claude. Task files and `docs/roadmap.md` merge without him.
- CLAUDE.md Rule 8 names the review level and the merge rule. The re-review on a new head replaces 0083's single review round for merging; 0083's other half stands: a finding that is not a correctness bug may become a task.
- nat20-runs stays out: it has no CI, and verdicts on runs are Stas's.

## Revisit when

A bad merge reaches the default branch through a 🟢, a second person joins who can approve PRs, or Claude Approvals becomes available on Stas's plan.

## Amendment (2026-12-11, table:Merge gate orders verdicts by id)

The gate no longer takes a stale `stas-ok` off: a run's view can be older than a label Stas has just added, so deleting could drop his fresh one. A stale label simply no longer counts, and he adds it again. Verdicts are ordered by review id, not by the time posted, so two reviews in the same second keep their order. Nothing else in this record changes.
