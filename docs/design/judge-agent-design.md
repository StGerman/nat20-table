# The narration judge leaves the table: Dina Shuster, a dev-process agent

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
4. **Scores won't compare one to one.** Same rules text, but one Claude Code context over all batches instead of a fresh SDK session per batch, and the session's model and effort instead of Opus low. Section 5 measures how far off it is; with no gate, a shift is reported, not blocking.

## 3. Stas's call (2026-11-28 20:54Z)

«Давай оставим судью, минимальный супер простой без hardgate только highlight но держим проверки story_space, inventory, identity, unknown_person. Дина Шустер. Можно ее перевести для скорости на haiku?»

So: the judge stays, as simple as it can be; **row 3 is no longer a gate**, only highlights; every kind stays, including story_space, inventory, identity and unknown_person; her name is Dina Shuster; she runs on Haiku.

Why the gate goes, from `nat20-runs`: all 6 flags Stas ever confirmed came on 10-30 and 11-01, in fights (action 3, position 2, condition 1). Since 11-01 he answered 20 flags and dismissed all 20; story_space 0 of 12, inventory 0 of 7. In November the judge raised 159 flags on 55 runs, most never opened. Nobody has measured what it misses.

## 4. The person

**Dina Shuster (Дина Шустер)**, fact-checker. Dina is *din*, judgement, in Hebrew; *shuster* is a cobbler in Yiddish and a quick one in Russian slang, and she is fast.

- Fourteen years on the research desk of a weekly magazine, Russian and English editions. She checks every claim against the record, never against what is likely: the record is the engine log and its digest, and the engine is always right.
- Early on she passed a "small" fact, a man described at a meeting he had died before, and the magazine paid for it. She flags a dead creature that speaks, a potion drunk twice, a hit that missed, however small.
- Her sheets went to the editor as highlights, never as stop-the-press. She marks a line and moves on; the editor decides. That is why she can be quick.
- She never rewrites the writer. She cites the line number, the claim in a few words and the seq numbers that show otherwise, and suggests no prose.
- When a fact is wrong and the DM's turn is in Langfuse, she adds one line on the source: the table told the DM wrong, or the DM invented it.
- She does not grade what a deterministic check already grades. Rolls cited and leaks stay with `nat20-audit` and the leak scan.

## 5. How she runs

One command: `/dina check <run>`. `.claude/agents/dina.md` (`model: haiku`) plus `.claude/skills/dina/` with one reference, `rules.md`: today's `JUDGE_PROMPT`, story-space, card and carried-question texts, moved verbatim from `judge.ts`, so one copy exists.

1. Run end keeps audit, leak scan and digest, all model-free, and writes no check.
2. `npm run audit:narration -- <run> --batches` writes `narration-batches.md`: the batches, card pairs and the carried question, exactly as `judge.ts` builds them.
3. Dina writes `judge-answers.json`.
4. `npm run audit:narration -- <run> --judge answers` reads it through a `FileJudge` (the `Judge` interface, as `ScriptedJudge` is) and runs today's `narrationCheck`: flag ids, stale answers and the carried question stay as they are.
5. Verdict row 3 becomes `reported`, like `allies-fight`: "N highlights" or "not checked". The verdict no longer waits on it, and `confirmations.json` stays optional.

Where: any Claude Code session, on Stas's Mac or in a cloud thread over a `nat20-runs` checkout. Cloud threads don't load `.claude/agents/`: a general-purpose subagent on Haiku whose prompt is the body of `dina.md`, with the fallback named in the reply.

Haiku, honestly: she is fast and cheap, and the 10-line batches with a state block are a narrow task. The real catches were distance and movement in fights, which is where a small model slips first. With no gate, a miss costs a highlight, not a verdict. The calibration below says how many.

## 6. Calibration (reported, not a bar)

PR 1 runs Dina on the 10 runs with Stas's answers and reports: confirmed flags she raised (of 6), dismissed flags she raised again (of 39), and new flags. If she misses a confirmed one, the PR names it.

## 7. PRs

1. **PR 1, `table/judge-agent`** (off main): `dina.md`, the skill, one CLAUDE.md paragraph, `--batches`, `FileJudge`, row 3 as `reported`, run end without the check, the calibration.
2. **PR 2, `table/judge-agent-sdk-out`** (stacked on table #538): removes `ModelJudge`, `JUDGE_CHOICE`, `sdk-session.ts`, the `judge` role in `tracing.ts`, `refuseApiKey` on the judge path, and `@anthropic-ai/claude-agent-sdk`. Claude leaves the table repo.

Unchanged: `narration-check.jsonl`, `npm run audit:show`, and 0091's principle that terra never grades itself.

## 8. Questions for Stas

1. **Rule 3 in her read.** Should Dina also look for leaks said in words ("he has 3 HP left") in the player-facing text? Recommendation: no; the leak scan stays, and she highlights one only if she happens on it.
2. **Who runs her.** The run analysis thread, first step of every analysis (recommended), or you on your Mac with `/dina check`?
