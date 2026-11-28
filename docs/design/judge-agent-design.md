# The narration judge leaves the table: Dina Shtern, a dev-process agent

- **Status:** Proposed, for Stas's review. No task rows until he accepts it.
- **Date:** 2026-11-28
- **Decision:** [0110](../decisions/0110-narration-judge-is-a-dev-process-agent.md)
- **Asked by:** Stas, 2026-11-28 20:24Z: «А мы можем судью сделать частью дев процесса а не рантайма … сделаем судью таким-же как Лев, Зоя, Ян и Вера персонажем».

## 1. What the judge does today

At the end of every run with a model DM, `driver.ts` runs three post-run stages; one more is `npm run audit:narration`:

| Stage | What it checks | Model? | Acceptance row |
|---|---|---|---|
| `nat20-audit` | every roll in the transcript is in the engine log (Rule 4) | no | 2 |
| leak scan, seat-wire scan | nothing hidden reaches a player (Rule 3) | no | `leak` |
| `nat20-digest` | replays the engine log; writes `narration-digest.jsonl`: per narration line, the scene, round, turn, every creature's HP, life state, conditions, positions, the party's equipment and the engine lines since the last narration | no | input to row 3 |
| `ModelJudge` (`game/src/check/judge.ts`) | each batch of 10 lines against its digest: 12 flag kinds (hp, death, position, condition, action, surrender, inventory, identity, not_in_fight, unknown_person, story_space, invented_on_card), plus untracked props and the M13 carried question | **Claude, Opus 5.5 low, Agent SDK, ~0.40 USD a run** | 3 |

Output: `narration-check.jsonl`; Stas confirms or dismisses each flag in `confirmations.json`; `verdict.json` row 3 reads both.

Only the fourth stage needs a model. It is also the last thing in the table repo that imports `@anthropic-ai/claude-agent-sdk` once table #538 lands (`sdk-session.ts` keeps `AgentSession` for the judge only).

## 2. Is the data there? (checked 2026-11-28)

| Data the judge needs | Where it is | Verdict |
|---|---|---|
| The DM's narration lines | `transcript.jsonl` in the run folder; also the `narrate` tool calls in Langfuse | present |
| Engine state per line (HP, positions, conditions, inventory) | only `session-log.jsonl` replayed by `nat20-digest` into `narration-digest.jsonl` | **not in Langfuse**; present in every run folder |
| Run folders | `nat20-runs` (`runs/<id>/`, all files incl. digest, 53 runs with a check) and `/mnt/project-files/engine/<milestone>/runs/` | present |
| Stas's past answers | `confirmations.json` in 10 runs: 45 answered flags, 6 confirmed, 39 dismissed (2 more unanswered) | present: a calibration set |
| Why the DM said it (its input, tool calls) | Langfuse, session = run id, `dm.*` traces with input and output | present for Claude runs to 2026-11-27 |

Gaps:

1. **Langfuse cannot judge on its own.** It holds model input and output, not the engine's state. "Read the logs from Langfuse" works for *why* a line is wrong, not *whether*. The judge reads the run folder; Langfuse is its second source.
2. **No terra run is in Langfuse yet.** Every traced session from 11-15 to 11-27 is Claude. The Responses loop does send its turns (`responses/turn.ts`, the same `TracedTurn` shape), but the terra runs on Stas's Mac on 11-28 printed `tracing: off`: the shell sets two of the three `LANGFUSE_*` variables, so `.env` is ignored. Once all three come from one place, the first terra run must be checked for `dm.*` traces with input, output and `narrate` calls.
3. **A run folder needs its digest.** Run end writes it today only as part of the narration check. It has to stay at run end, model-free, for every run.
4. **Scores won't compare one to one.** Same rules text, but one Claude Code context over all batches instead of a fresh SDK session per batch, and the session's model and effort instead of Opus low. Section 5 is how we find out how far off it is.

## 3. The person

**Dina Shtern (Дина Штерн)**, fact-checker. Dina is *din*, judgement, in Hebrew. Alternatives if the name doesn't sit: Rivka Emet, Mira Kogan.

- Fourteen years on the research desk of a weekly magazine, Russian and English editions. She checks every claim against the record, never against what is likely: the record is the engine log and its digest, and the engine is always right.
- Early on she passed a "small" fact, a man described at a meeting he had died before, and the magazine paid for it. She flags a dead creature that speaks, a potion drunk twice, a hit that missed, however small.
- Her editor stopped reading her sheets the year eight flags in ten were nitpicks. She flags only what the record contradicts, lists props it doesn't track as untracked, and keeps her own score against Stas's answers: a dismissed flag counts against her.
- She never rewrites the writer. She cites the line number, the claim in a few words and the seq numbers that show otherwise, and suggests no prose.
- When a fact is wrong she calls the source. She opens the DM's turn in Langfuse and says which it was: the table told the DM wrong (a prompt or projection bug, a task for the table) or the DM invented it (a model slip, a task for the prompt).
- She does not grade the rules a deterministic check already grades. Rolls cited and leaks stay with `nat20-audit` and the leak scan: a model never replaces a check that can be code.

## 4. How she is invoked

`.claude/agents/dina.md` plus `.claude/skills/dina/` with two references, like her colleagues:

- `/dina check <run>`: reads the run folder (local, `nat20-runs`, or project files), writes `narration-check.jsonl` in today's format and re-writes the verdict. Stas confirms flags the way he does now.
- `/dina why <run> <flag id>`: the Langfuse read for one flag: what the DM was told, what it called, where the wrong fact came from.

`references/rules.md` holds today's `JUDGE_PROMPT`, story-space, card and carried-question texts, moved verbatim from `judge.ts`: one copy, in her skill, not two.

The mechanics stay in code and stay model-free:

1. Run end keeps audit, leak scan and digest. The narration stage writes the digest and no check; row 3 reads `pending: no narration check yet (/dina check <run>)`.
2. `npm run audit:narration -- <run> --batches` writes `narration-batches.md`: the batches, card pairs and carried question exactly as `judge.ts` builds them today.
3. Dina writes `judge-answers.json` (per batch: flags and untracked; per card pair: invented or not; the question's answer).
4. `npm run audit:narration -- <run> --judge answers` reads it through a `FileJudge` (the `Judge` interface, as `ScriptedJudge` is), validates it, and runs today's `narrationCheck`: flag ids, stale answers, the carried question and the verdict stay as they are.

Where she runs: any Claude Code session, on Stas's Mac or in a cloud thread over a `nat20-runs` checkout. Cloud threads don't load `.claude/agents/`: as with Vera, a general-purpose subagent whose prompt is the body of `dina.md`, with the fallback named in the reply. A run analysis thread runs `/dina check` first.

## 5. Adoption bar (no model in the bar itself)

Before the old judge goes, Dina checks the 10 runs that have Stas's answers, and the PR reports, per run and in total:

- confirmed flags she also raised (target: 6 of 6);
- dismissed flags she raised again (today's judge: 39 of 45 answered flags were dismissed, about 13% precision; target: fewer than half of those 39);
- new flags, listed for Stas, not counted.

If she misses a confirmed flag, the PR says which and why, and the old judge stays until Stas decides.

## 6. What changes, and in which PRs

1. **PR 1, `table/judge-agent`** (off main): `dina.md`, the skill and its two references, one CLAUDE.md paragraph like Yan's, `--batches`, `FileJudge`, the run-end change in §4.1, the calibration in §5. The old judge still works.
2. **PR 2, `table/judge-agent-sdk-out`** (stacked on table #538): removes `ModelJudge`, `JUDGE_CHOICE`, `sdk-session.ts`, the `judge` role in `tracing.ts`, `refuseApiKey` on the judge path, and `@anthropic-ai/claude-agent-sdk` from `game/package.json`. Claude leaves the table repo.

What does not change: `narration-check.jsonl`, `confirmations.json`, `verdict.json` row 3, `npm run audit:show`, and 0091's principle that terra never grades itself: Dina runs on Claude, in Claude Code.

## 7. Costs, honestly

- No API dollars: about 0.40 USD a run moves onto Stas's Claude subscription, as Lev and Zoya do.
- An unattended run no longer finishes with row 3 checked. Someone has to run `/dina check`. That is a step a person or a thread has to remember; the analysis thread is where it goes.
- One long context over 15 batches can drift late in a run. If the calibration shows misses in the last third, she checks in two halves.

## 8. Questions for Stas

1. **The person.** Dina Shtern, fact-checker, as in §3? Or Rivka Emet, Mira Kogan, or a name of yours?
2. **Rule 3 in her read.** Leaks are a model-free scan today (`leak` row, 0 leaks on the last runs). Should Dina also read the player-facing text for paraphrased leaks ("he has 3 HP left" said in words)? Recommendation: no; the scan stays the gate, and she flags one only if she happens on it.
3. **Calibration bar.** Is 6 of 6 confirmed and fewer than half of the 39 dismissed the right bar to retire the SDK judge?
4. **Who runs it on exit runs.** The analysis thread, as it already analyses every run (recommended), or you on your Mac with `/dina check`?
