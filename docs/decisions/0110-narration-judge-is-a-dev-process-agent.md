# 0110. The narration judge is a dev-process agent, not a runtime stage

- **Status:** Proposed
- **Date:** 2026-11-28
- **Decided by:** Stas, thread "Make the judge a dev-process agent": asked 2026-11-28 20:24Z; no gate, all kinds kept, Dina Shuster on Haiku 20:54Z; design `docs/design/judge-agent-design.md`; accepted on merge
- **Amends:** [0091](0091-table-moves-to-chatgpt.md): its judge clause ("Claude stays only in … the narration judge") stays true in principle; the judge moves out of the table's code into a Claude Code agent

## Context

After table #538 the table plays only on its Responses loop. The narration judge (acceptance row 3) is the last code in nat20-table on the Claude Agent SDK: `ModelJudge` in `game/src/check/judge.ts`, Opus 5.5 low, run at the end of every model-DM run on Stas's Mac, about 0.40 USD a run. Checked 2026-11-28: the engine state a judge needs per line is in every run folder (`narration-digest.jsonl`, `nat20-runs`), not in Langfuse; Langfuse holds why the DM said what it said. Stas's answers on 45 past flags (6 confirmed, 39 dismissed) give a calibration set: all 6 confirmed came on 10-30 and 11-01, in fights; since 11-01, 20 answered and 20 dismissed; 159 flags on 55 November runs, most never opened.

## Options

### A. Keep `ModelJudge` on the SDK at run end
- Pro: no work; every run ends with row 3 checked; scores compare with the past ones.
- Con: the Claude SDK and Claude Code stay a dependency of the table repo for one stage.

### B. Move `ModelJudge` to terra in the run
- Pro: one provider, one loop; the SDK leaves.
- Con: terra grades terra, which 0091 rules out; past scores stop comparing.

### C. A persona agent in the dev process (Dina Shuster), reading the run folder and Langfuse
- Pro: the SDK leaves the table; the judge sits with Lev, Zoya, Yan and Vera, where the rules text is easy to read and change; Langfuse adds the cause of each flag.
- Pro: the deterministic stages (rolls cited, leak scan, digest) stay at run end, untouched.
- Con: an unattended run ends with row 3 unchecked until someone runs `/dina check`.
- Con: scores shift with the model (Haiku) and one context over all batches; the calibration on the 45 answered flags reports by how much.

### D. Drop the model judge
- Pro: nothing to run or read.
- Con: no evidence at all for row 3, and the fight slips it did catch go unseen.

## Decision

C, simplified (Stas): Dina Shuster, `/dina check <run>`, on Haiku, every flag kind kept, writing the same `narration-check.jsonl`. Row 3 stops being a gate: its flags are highlights, reported like `allies-fight`. The SDK judge goes in a second PR.

## Consequences

- Run end writes the digest and no check; verdict row 3 is `reported` and never blocks a verdict.
- New: `.claude/agents/dina.md`, `.claude/skills/dina/`, `npm run audit:narration -- --batches` and `--judge answers` (`FileJudge`).
- The run analysis thread runs `/dina check` as the first step of every analysis; Dina does not look for leaks (Stas, 20:56Z).
- Gone in PR 2: `ModelJudge`, `JUDGE_CHOICE`, `sdk-session.ts`, the `judge` Langfuse role, `@anthropic-ai/claude-agent-sdk`.

## Revisit when

- Stas finds a contradiction in a run that Dina did not highlight; or
- the table needs a judge at the table itself (a live check during play).

## Sources

- Design: `docs/design/judge-agent-design.md`
- Table #538 (the Claude loop leaves the table), decision 0108 in it
- Langfuse sessions 2026-11-15 to 2026-11-27 (all Claude); `nat20-runs` runs with `confirmations.json`
