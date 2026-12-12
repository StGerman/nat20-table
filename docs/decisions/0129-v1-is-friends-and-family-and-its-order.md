# 0129. v1.0 is Friends and Family, on four needs, in Stas's order of 2026-12-11 and 2026-12-12

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Stas, in the threads of 2026-12-11 (18:18Z to 20:47Z) and 2026-12-12 (07:45Z), quoted in `docs/roadmap.md` "Order now"; the record itself on his «Ok for all recommendation» (2026-12-12 08:21Z, thread "Plan the road to v1.0", ask 4: record what v1.0 is and its order, as Proposed, for his approval). Proposed until he comments `/lgtm` on its PR (decision 0126); not accepted before that.

## Context

Until 2026-12-12 no decision record said what v1.0 is or in what order the work toward it runs; `docs/roadmap.md` "Order now" stood on Stas's lines in the threads. Rule 8 asks for a record when a decision with real alternatives is made. The Decision section below quotes that section of `docs/roadmap.md`; each option names its own source.

## Options

### A. The order before table #714, which did not say what v1.0 is
`docs/roadmap.md` as it stood before table #714: the page of 2026-11-21 (main d63e333) with its additions of 2026-11-28 and 2026-12-11 (`git show c3be6d7d:docs/roadmap.md`). It names v1.0 once, in the heading of its SRD tier 1 section (table #710), and says neither what v1.0 is nor its order. Replaced by Stas's order of 2026-12-11 and 2026-12-12; he gave no pros and cons for it.
- Pro (Claude's): nothing has to be decided.
- Con (Claude's): it does not say when the game can be shared, which is the reason Stas gives under C.

### B. Friends and family test the Demo Run after Milestone 7
CLAUDE.md Scope, acceptance 6 ("checked in friends-and-family testing after Milestone 7"); decision 0043 (Stas: "I will test them myself and give to friends and family"); `docs/milestones/milestone-7-demo-acceptance.md` §1. Not weighed by Stas on 2026-12-11; listed by Yan.
- Pro (Claude's): the Demo Run's acceptance is closed (decision 0059).
- Con (Yan's): the Demo Run plays the four pregens; making one's own hero, cloud deploy and SRD tier 1 are not in it.

### C. v1.0 = Friends and Family, on three objectives and four needs, in Stas's order (chosen)
- Pro: Stas's reason (2026-12-11 19:13Z, a comment on the OKR draft): "My main goal is to find more people to build the game; that's why we need v1 and the ability to share the game! We need to scale." and "Before that, we are limited by my time and weekends. In order to do this, I need v1 and SRD coverage to win the people."
- Con (Claude's): on 2026-12-12 cloud deploy and the Chapter 1 glue have no doc on main, and v1.0 has no date.

## Decision

C.

**What v1.0 is.** v1.0 = Friends and Family (Stas, 2026-12-11 18:38Z and 18:50Z), on three objectives: Play (a stranger can play it), Build (a stranger can build it), Scale (work does not wait on one person) (20:42Z). v1.0 needs:

1. the own hero and prologue;
2. cloud deploy (18:38Z);
3. Chapter 1, "The Silent Mill plus glue": one playthrough from making the hero to the end of Arachas, The Godmother inside it (18:50Z);
4. SRD tier 1, KR B9 (20:42Z: «B9 нужен к v1.0»): monsters up to CR 4 («рейтинг опасности до 4»).

**The order.** Priorities (2026-12-11 18:18Z): 1 own hero and prologue; 2 CON-56 and agent turns on rig (decision 0123); 3 nat20 content toward the whole SRD. «Камень» A and B are deprioritised. Levels 5 to 10 wait for Chapter 2 (20:24Z). On 2026-12-12 07:45Z («1. Да 2. Оба паралельно … 4. Отдавай яну и включи пожалуйста TS leave в ближайшую итерацию»): Restrained is the first core PR, on its own (ENG-53); the hero's core half and the SRD bestiary run in the fork in parallel, beside the Rust table's cutover; CON-56, the TypeScript leaves, is in the nearest iteration; the front door and the store-readiness check are owned by Stas or his PR and marketing colleague (answer 3), not a Claude thread.

**Not decided here:**
- whether several sessions in parallel are a v1.0 need: at 18:18Z he named them, with cloud deploy, as missing from the roadmap; his 18:38Z line on what v1.0 depends on names cloud deploy and not the sessions. `docs/roadmap.md`, from table #720 on, keeps them in the cloud deploy box (Claude's reading); main 5cecc6a5 still words the need "cloud deploy, with several sessions in parallel";
- whether v1.0 brings back decision 0043's repeatability bar and latency gate: its "Revisit when" is "Before anyone outside friends and family plays", and the Play objective is a stranger playing;
- whether SRD tier 1 "whole" counts the rule-bound boxes (Wings, Summons, Water, the long tail): open until his PR and marketing colleague's buy-in (2026-12-11 20:47Z); until then they are not ordered before v1.0;
- a date for v1.0;
- the OKR draft's key results and scores: Claude's draft, not accepted numbers.

## Consequences

- `docs/roadmap.md` "Order now" follows this record; a change to the order changes both. Table #720 replaces its "Waiting on Stas" ask for this record and adds to its line "No accepted decision record carries this order" that this record is Proposed; that line is rewritten when the record is accepted.
- It supersedes no record. 0043 stays as written; whether v1.0 meets its "Revisit when" is listed above as not decided. 0059's "Revisit when" (friends-and-family testing finds a gating row failing on the build friends install) stays as written. 0099 is untouched.
- Owed, not done here: CLAUDE.md's Milestones section lists the milestones to 12 and sends the order to `docs/roadmap.md`; a line pointing to this record, once accepted, is a CLAUDE.md change for Stas. Its "Work one milestone at a time, in order, unless the task list says a row is independent" is met by `tasks/own-hero/milestone.md` (landed with table #720) and `tasks/srd-bestiary/milestone.md`, which say their rows run in parallel on Stas's 07:45Z answer.

## Revisit when

The PR and marketing colleague's buy-in answers whether the rule-bound boxes gate v1.0; or a v1.0 need is dropped or added.

## Sources

- `docs/roadmap.md`, "Order now" and "SRD tier 1" (main 5cecc6a5, table #714).
- Threads: 2026-12-11 (Stas's lines from 18:18Z to 20:47Z, quoted in `docs/roadmap.md`); "Plan the road to v1.0", named "Map dependencies between milestones" until 2026-12-12 (07:45Z and 08:21Z).
- Dependency map: <https://claude.ai/artifact/Bxb6tbGe9thQps3Dm3L6qw>. OKR draft: <https://claude.ai/artifact/7mRrq8pVynHy1KCDDHUTnq>.
- The order before table #714: `git show c3be6d7d:docs/roadmap.md`.
