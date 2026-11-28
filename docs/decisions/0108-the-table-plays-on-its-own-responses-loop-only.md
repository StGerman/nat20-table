# 0108. The table plays on its own Responses loop only; the Claude loop leaves the table

- **Status:** Proposed
- **Date:** 2026-11-28
- **Decided by:** Stas in the variant 4a thread, 2026-11-28 18:41Z, answering the 4a design (StGerman/nat20-app#5), which kept the Claude loop beside the new one: «Только вместо … Anthropic не предоставляет возможностей логина и переиспользования подписки легально, это серая зона. Мы можем всегда добавить нового провайдера, а мёртвый код в приложении это большая проблема». Accepted on merge.

## Context

Decision 0091 moved the table to the player's own ChatGPT plan and kept the Claude Agent SDK loop (`AgentSession`) for the narration judge only. Decision 0105 (variant 4a) has the table compose every call and the player's device carry it. The 4a design kept `AgentSession` beside `ResponsesSession`, chosen per run by `--loop`, so the Claude benches of AGT-150 could still be recorded. That left every seat able to play on a Claude subscription through Claude Code, a reuse Anthropic offers no sign-in for, and a second loop of code that a shipped table never runs.

## Options

### A. Both loops, chosen per run (the 4a design, PR #530)
- Pro: the Claude benches of AGT-150 can still run; nothing is removed.
- Con: a grey-zone path to a Claude subscription stays in the table; a whole second loop, its settings and its spike stay as dead code for the shipped table.

### B. The Responses loop only at the table
- Pro: one loop, one provider, one way a model call is made; nothing of Claude in what plays; a new provider is added behind `ResponsesTransport` when one is wanted.
- Con: the AGT-150 Claude baseline benches can't be recorded on the table any more; the narration judge stays on Claude until it is moved too.

## Decision

B. Every seat (the Narrator, the AI players, the suggester, the describer, the all-AI prompt check) plays on `ResponsesSession`, over the phone's relay or, for benches on Stas's Mac, `DirectTransport`. The `--loop`, `--transport` and `--craft` settings, the craft-as-skills mode and the Milestone 6 Agent SDK spike are removed.

## Consequences

- `game/src/agents/turn-session.ts` holds what a session is (tools, config, turn, tracer) with no provider SDK; `sdk-session.ts` keeps `AgentSession` for the narration judge (`game/src/check/`) only, per 0091, and nothing that plays imports it.
- Every run profile and default names `gpt-6.1-terra` (Stas, 2026-11-28); a model flag that is not a ChatGPT model is refused before the run.
- `--seat-lan` makes the phone the relay; a run with no phone posts with `NAT20_CHATGPT_TOKEN_FILE`. The preflight checks that file instead of Claude Code.
- AGT-150's Claude baseline benches are not recorded; the terra bench stands alone. Whether the narration judge moves off Claude too is Stas's call.
- The lines that named Claude in a stop now name ChatGPT and Fine Print; they still go to Vera.

## Revisit when

A second provider is wanted (it goes behind `ResponsesTransport`), or Anthropic offers a sign-in for apps.
