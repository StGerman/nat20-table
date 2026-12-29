# 0126. Stas lets a held PR through with a `/lgtm` comment, not a label

- **Status:** Accepted; supersedes [0125](0125-auto-merge-behind-green-review.md) in part (the `stas-ok` label); superseded in part by [0133](0133-one-lgtm-holds-for-the-pr.md) (one `/lgtm` holds through later pushes) and [0173](0173-stas-reads-a-design-before-or-after-it-merges.md) (a design path no longer waits for it)
- **Date:** 2026-12-12
- **Decided by:** Stas. Thread "Auto-approve code PRs without Stas": his ask «а можем перейти на slash-commands? Something like `/lgtm`?» (2026-12-11 22:02Z) and his «Делай» (2026-12-12 05:43Z) on Claude's proposal.

## Context

Under 0125, `stas-gate` held a PR that touched a design path, or had five 🟠 verdicts, until Stas added the label `stas-ok` after the last push. A label stays on the PR after a push, so the gate had to take stale labels off, which raced with Stas adding a fresh one and left him a ticked label he had to remove and add again. A label is also awkward to set from a phone.

## Options

### A. Keep the label
- Pro: already built and merged (table #707, table #709).
- Con: stale labels must be taken off, with a race the gate can only narrow; two clicks to re-approve.

### B. A `/lgtm` comment
- Pro: one line typed anywhere, the phone included; a new push makes an older comment stop counting by its time alone, so nothing is ever removed; the gate needs only read access to issues.
- Con: a comment's own workflow run attaches to the default branch, not to the PR's head, so it can't pass the required check itself: a second workflow, `lgtm.yml`, re-runs the PR's merge-gate run, and the result shows about half a minute later.

## Decision

B. `stas-gate` passes a held PR when the repository owner's own latest `/lgtm` comment (written in GitHub, not through the Claude app) is newer than the head's push and the last base change or force-push. `lgtm.yml` re-runs merge-gate on any comment Stas writes, edits or deletes on a PR, and the gate decides what counts. A `/lgtm` is the word alone at the start of the comment, in any case; `/lgtm?` or `/lgtm-ish` is not one. Everything else in 0125 stands.

## Consequences

- `merge-gate.yml` no longer listens to label events and no longer deletes anything; a head's push time is when this PR first ran merge-gate on it, so every later run, whatever its event, compares a `/lgtm` with that; `lgtm.yml` needs `actions: write` to re-run a run. It also runs when Stas edits or deletes a `/lgtm`, so taking one back holds the PR again. Only a new, unedited conversation comment counts, not a review body, because anyone with write access can edit a comment; `lgtm.yml` also acts only on events Stas himself caused.
- A re-run keeps the workflow file of the run it repeats, and `pull_request_target` runs the base branch's copy, so a PR stacked on a branch cut before this change keeps the label rule until its base is updated from main. A PR whose last merge-gate run predates this change is judged by the old label rule until a new push or edit starts a fresh run; its thread pushes or edits it once before asking for `/lgtm`.
- CLAUDE.md Rule 8 and system design §5.3 say `/lgtm` instead of `stas-ok`; nat20-app and the fork get the same workflows (app #60, core #102); the `stas-ok` labels are deleted once all three are merged.
- Like the label, it guards against mistakes, not malice; only the owner's own comment counts.

## Revisit when

A second person should be able to approve design PRs, or GitHub offers a required approval that counts the owner's own PRs.
