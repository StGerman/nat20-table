# 0112. The terra bench closes as measured; the Narrator's prompt stays as it is

- **Status:** Proposed
- **Date:** 2026-12-04
- **Decided by:** Stas in the AGT-150 thread, 2026-12-04 07:07Z, on the card «Остановить правки промпта или играть четвёртый раунд?»: «Стоп, закрыть AGT-150». Accepted on merge.
- **Amends:** scope `docs/scope/sign-in-with-chatgpt-scope.md` §4 row 4

## Context

Scope §4 row 4 asked for a terra card bench on at least 10 cards, scored by the narration judge against two recorded Claude benches, with fewer than 1 in 10 narrations hedging. Decision 0108 took the Claude loop off the table before the Claude benches were recorded, and decision 0110 made the judge's flags highlights with no gate, so the row could no longer be met as written.

What was run instead, on Stas's Mac on the table's own loop (reports in `/mnt/project-files/engine/siwc/agt-150/`): three rounds on the 5 cards the bench reaches, 14 to 15 typed lines each, with dm v1, v2 and v3 (v2 and v3 at the Langfuse `staging` label, each v1 plus lines by Zoya), and a replay on terra of the two lines files Stas typed for the 2026-11-15 Opus benches.

| | round 1 (dm v1) | round 2 (dm v2) | round 3 (dm v3) |
|---|---|---|---|
| narrations that hedge a settled outcome | 0 of 31 | 0 of 38 | 0 of 39 |
| Latin letters in Russian words | 0 | 0 | 0 |
| own moves, of typed lines | 0 of 14 | 1 of 15 | 2 of 15 |
| empty closing calls, of Narrator calls | 26 of 65 | 16 of 64 | 17 of 66 |
| cache | 80% | 76% | 75% |
| median s a call, by run | 2.6 to 3.3 | 2.4 to 3.1 | 2.8 to 3.8 |
| p95 s a call, by run | 5.1 to 9.9 | 4.0 to 6.4 | 4.8 to 7.4 |
| Dina's highlights | 2 | 6 | 2 |
| Zoya | not good enough to play on yet | the same | the same |
| Vera | a passenger | a passenger | a passenger |

- Own moves follow the rule, not the model. `OWN_MOVE_RULE` allows a move only when one of the card's written choices is what the words bring if they work, and otherwise orders narration only and a person who asks something back. Under the same rule Opus made 2 own moves in the 25 typed lines of its recorded card benches (nat20-runs). The replay ran 10 of those lines twice: terra made the `salt_on_credit` move Opus had made, in both passes, and never the crow move Opus made once (2 of 20 against 2 of 10). On a near fit terra may read the rule narrower than Opus; four lines can't say.
- The prompt rounds did not converge. Round 2's line removed the closing menus and took the companion's weighing with them. Round 3's lines put wants in people's mouths, and with that the reeve told the Millbeck toll, which fair_in_wend keeps behind the `alehouse_talk` check, a card lost its lame horse, and outcomes handed back as a question rose from 6 to 10 of 15 answers. One draw per card per variant is also noisy: the two runs of one card differ within a round.
- Zoya withdrew her round 3 `checks` paragraph and wrote replacements for both lines; they are in the round 3 report and were not run.

## Options

### A. Stop and close AGT-150 on what was measured
- Pro: what the row was written to guard against (terra hedging its own outcomes, 3 of 5 spike draws) did not happen once in 108 narrations, with no hedge line.
- Pro: the faults Zoya and Vera name sit mostly in the own-move rule and the order of the wake, which more prompt rounds can't reach.
- Con: the table goes to the exit pair (AGT-151) with a Narrator the dramaturg calls not yet good enough to play on, and with Vera a passenger.
- Con: the bench covered 5 cards, not 10, and has no baseline to stand beside.

### B. A fourth round with Zoya's replacement lines, three passes a card
- Pro: three passes would tell a real change from a draw.
- Con: about an evening of runs for wording that two rounds showed trades one fault for another; the rule's cap stays.

### C. Fix the order of the wake first, then bench again
- Pro: goes at causes words can't reach (the rest told before the night card, an own move's narration written before its roll).
- Con: it is design work on the wake and the own move, which Cards become scenes (0109) and the stake design (0083) are about to change; the milestone waits on it.

## Decision

A. AGT-150 is done. The Narrator and the players stay on gpt-6.1-terra. `game/prompts/dm.md` stays dm v1 with its `model` part empty; dm v2 and v3 are not pulled, v3 must never be labelled `production`, and the `staging` label is back on dm v1 (moved 2026-12-04), so a `PROMPTS=langfuse:staging` run plays the files' text again. Scope §4 row 4 is reworded to what the bench can show: fewer than 1 in 10 narrations hedge, calls and time are reported, Zoya's and Vera's reads and Dina's highlights are recorded and are not a gate.

## Consequences

- Row 4 passes on the hedge count alone. The reads of Zoya and Vera stand as written above, and the exit pair is where Stas next judges the narration.
- What the bench found and prompt words can't fix. None is a task until Stas takes it up:
  1. The own-move rule's cap: a person can't answer yes, no or a price to an attempt that is not a move; a won move runs a written choice that carries its own check, so a success can end in a loss; a failed move costs nothing in the fiction. Decision 0083 removes the cap; its stake design is in the backlog.
  2. An own move's narration is written before its roll, so the attempt can only be answered in the beat after.
  3. The camp's rest is logged before the night card, and the Narrator tells it.
  4. A world NPC's DM-only note reaches a scene whose pack does not cast him.
  5. The empty closing call is still made in `scene_open` and `road`.
  6. The card bench reaches no chained card and no place's night card, casts no vote for a written choice, and runs one draw per card. A bench that counts own moves needs lines tagged as question, written choice, fit or no fit.
- AGT-141 still waits for its bench fight fixture on the `WebSeat`, which was to be recorded with the Claude benches. Closing AGT-150 leaves it no bench to ride on; its Status says so, and what happens to it is Stas's call.

## Revisit when

- The exit pair (AGT-151) shows narration Stas won't accept; or
- the own-move rule changes (the stake design leaves the backlog, or cards become scenes), which makes a new bench worth its evening.

## Sources

- `/mnt/project-files/engine/siwc/agt-150/`: `bench-results-2026-12-03.md`, `bench-results-r2-2026-12-04.md`, `bench-results-r3-2026-12-04.md`, with Vera's and Zoya's pages in full
- table #552, #553, #554: what the bench fixed on the way
