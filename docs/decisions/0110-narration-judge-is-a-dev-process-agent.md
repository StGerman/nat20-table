# 0110. The narration judge is a dev-process agent, not a runtime stage

- **Status:** Proposed
- **Date:** 2026-11-28
- **Decided by:** Stas asked for it in the thread "Make the judge a dev-process agent", 2026-11-28 20:24Z; design `docs/design/judge-agent-design.md`; accepted on merge
- **Amends:** [0091](0091-table-moves-to-chatgpt.md): its judge clause ("Claude stays only in … the narration judge") stays true in principle; the judge moves out of the table's code into a Claude Code agent

## Context

After table #538 the table plays only on its Responses loop. The narration judge (acceptance row 3) is the last code in nat20-table on the Claude Agent SDK: `ModelJudge` in `game/src/check/judge.ts`, Opus 5.5 low, run at the end of every model-DM run on Stas's Mac, about 0.40 USD a run. Checked 2026-11-28: the engine state a judge needs per line is in every run folder (`narration-digest.jsonl`, `nat20-runs`), not in Langfuse; Langfuse holds why the DM said what it said. Stas's answers on 45 past flags (6 confirmed, 39 dismissed) give a calibration set.

## Options

### A. Keep `ModelJudge` on the SDK at run end
- Pro: no work; every run ends with row 3 checked; scores compare with the past ones.
- Con: the Claude SDK and Claude Code stay a dependency of the table repo for one stage.

### B. Move `ModelJudge` to terra in the run
- Pro: one provider, one loop; the SDK leaves.
- Con: terra grades terra, which 0091 rules out; past scores stop comparing.

### C. A persona agent in the dev process (Dina Shtern), reading the run folder and Langfuse
- Pro: the SDK leaves the table; the judge sits with Lev, Zoya, Yan and Vera, where the rules text is easy to read and change; Langfuse adds the cause of each flag.
- Pro: the deterministic stages (rolls cited, leak scan, digest) stay at run end, untouched.
- Con: an unattended run ends with row 3 pending until someone runs `/dina check`.
- Con: scores shift with the context and model of the Claude Code session; the calibration on the 45 answered flags has to show by how much.

## Decision

C, if Stas accepts the design: the narration judge becomes the agent Dina Shtern, invoked as `/dina check <run>` in any Claude Code session, writing the same `narration-check.jsonl`. The SDK judge goes in a second PR only after Dina passes the calibration bar in the design (§5).

## Consequences

- Run end writes the digest and no check; verdict row 3 says the check is pending and names the command.
- New: `.claude/agents/dina.md`, `.claude/skills/dina/`, `npm run audit:narration -- --batches` and `--judge answers` (`FileJudge`).
- Gone in PR 2: `ModelJudge`, `JUDGE_CHOICE`, `sdk-session.ts`, the `judge` Langfuse role, `@anthropic-ai/claude-agent-sdk`.
- Run analysis threads run `/dina check` first.

## Revisit when

- Dina misses a flag Stas confirms on an exit run; or
- unattended runs pile up with row 3 pending for more than a week; or
- the table needs a judge at the table itself (a live check during play).

## Sources

- Design: `docs/design/judge-agent-design.md`
- Table #538 (the Claude loop leaves the table), decision 0108 in it
- Langfuse sessions 2026-11-15 to 2026-11-27 (all Claude); `nat20-runs` runs with `confirmations.json`
