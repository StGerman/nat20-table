# tender: milestone bids from the open rows

Goal: Stas awards the next milestone by number, knowing what each bid costs him.

## Read

- The open tasks (`cargo run -p xtask -- tasks`) and each milestone's `tasks/<folder>/milestone.md`; `docs/roadmap.md`.
- The latest run analyses and verdicts the caller names: findings without a row are open work too, marked "no row".
- The Delivery table in `docs/roadmap.md`, for what the last milestone cost.

## Build 2 or 3 bids

Group rows by the problem they solve, not by prefix. A bid that fixes one experience failure end to end beats two bids that each half-fix it. For each bid give:

| Field | How |
| --- | --- |
| Contains | row ids and no-row findings, one line |
| Exit criterion | one sentence, testable on a run |
| Size | a range in days from the Size legend in `TASKS.md` (S under 1, M 1 to 3, L over 3); elapsed days come from dates in `roadmap`, never from sizes |
| Stas's review | the number of PRs he must read |
| Exit runs | pairs, at about two hours of Stas each; one pair per milestone is the target |
| Run load | runs at their profile, from the last milestone's `usage.jsonl` |
| Leaves for later | what it does not fix |

Rows that fit no bid stay in the backlog with one word why (P2, waits on Stas, after milestone X).

## Page

The table of bids, then one sentence recommending one and why it is cheapest for the outcome. No rows are written: Stas awards, then `scope` drafts the spec.
