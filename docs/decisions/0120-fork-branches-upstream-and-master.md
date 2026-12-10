# 0120. Fork branches: `upstream` mirrors his `main`, `master` is ours

- **Status:** Proposed
- **Date:** 2026-12-10
- **Decided by:** Stas. In the thread "Sync upstream nat20 changes into fork demo", 2026-12-10 19:37Z: «переименовать demo в master или как-то по-другому… вместо main -> upstream… Demo уже не актуально»; he picked "upstream + master" on the card at 21:43Z, which Claude had recommended. Accepted on merge.

## Context

The fork StGerman/nat20 had two branches with names from October: `main`, an exact mirror of upstream `main`, and `demo`, our engine branch and the fork's default (decision 0023). The Demo Run closed on 2026-11-05 (0059), so `demo` no longer describes the branch. `main` reads as "ours" in every other repo of the project (nat20-table, nat20-app), but in the fork it is the one branch we never commit to. The table pins core by commit (`rev`), never by branch name, so a rename does not move the pin. GitHub sends links and fetches of a renamed branch's old name to the new one, as long as no branch takes the old name.

## Options

### A. `main` → `upstream`, `demo` → `master`
- Pro: each name says what the branch is. No old name is reused, so every record that says "fork `main`" or "`demo`" still reaches the right branch through GitHub's redirect. `master` is already the default branch in nat20-runs.
- Con: our fork's default is `master` while the table's and the app's are `main`.

### B. `main` → `upstream`, `demo` → `main`
- Pro: the same default name as nat20-table and nat20-app.
- Con: "fork `main`" in two months of records, memory and Cargo.toml comments flips meaning from the mirror to ours, and GitHub's redirect from the old `main` breaks when the new `main` takes the name.

### C. Keep `main` and `demo`
- Pro: no work.
- Con: the names keep misleading: `demo` is not a demo, and `main` is not ours.

## Decision

A: the mirror is `upstream` and our branch is `master`, the default. No name is reused, so old records keep pointing at the right branch.

## Consequences

- Rule 5, Rule 6, Rule 9 and the design-in-brief lines of `CLAUDE.md` say `upstream` and `master`. The `core-drift` job in `weekly.yml` builds against `master`.
- In the fork, `demo.yml` becomes `fork.yml` (workflow `fork-ci`, still on `master`; the required check stays `ci-ok`). `dependabot.yml`, `FORK.md`, `CONTRIBUTING.md` and the README say `master`. Upstream's `rust.yml` stays as he wrote it, so it no longer runs in the fork, because its trigger branch `main` is gone.
- The renames are two clicks in the fork's Settings (Branches) by Stas: `main` → `upstream` first, then `demo` → `master`. GitHub moves the default branch, the open PRs' bases and branch protection with each rename.
- Accepted decisions and closed records keep `demo` and fork `main` as written. Read them as `master` and `upstream`.
- The `nat20_demo::` registry namespace is a content id, not a branch name, so it stays.

## Revisit when

The fork stops taking upstream wholesale (a hard fork). Then `upstream` can be deleted.

## Sources

- Thread "Sync upstream nat20 changes into fork demo" (2026-12-10); upstream assessment in table #650 (`tasks/rust-table/CON-57.md`).
- Decision 0023 (the long-lived fork).
