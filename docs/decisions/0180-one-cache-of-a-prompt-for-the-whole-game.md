# 0180. One cache of an agent's prompt for the whole game

- **Status:** Proposed
- **Date:** 2026-12-30
- **Decided by:** Stas asked for one cache for the whole game (project chat, 2026-12-30: "давай 1 и 2 и toon"); Claude chose how, on the calls below

## Context

An agent's prompt is the same in every scene, but each scene's session paid for it in full on Sol and Astra. OpenAI's guide says that from GPT-5.6 on a request is kept only up to the end of its last message, or up to a breakpoint the caller marks.

Checked with 25 short calls to Sol on the ChatGPT sign-in, 2026-12-30, a prompt of 3,150 tokens:

| What was sent | Read from the cache |
|---|---|
| the same prompt and message under a new key | nothing |
| the same prompt and key, another first message | nothing |
| the prompt marked with `prompt_cache_breakpoint` | refused: not supported on this model |
| `prompt_cache_options` with a 12-hour life | refused: not supported on this model |
| the prompt with no message after it, then a session under the same key | nothing |
| the prompt and one fixed message, then two sessions that begin with both, under the same key | 3,164 of 3,176 tokens, both times |

## Options

### A. Mark the end of the prompt
- Pro: OpenAI's own way, with no extra call.
- Con: the ChatGPT sign-in refuses it.

### B. One session for the whole game
- Pro: the prompt is read once.
- Con: the history of all scenes comes with every call, and a new scene could no longer start clean.

### C. A shared key, a fixed first message, and one reading of the two by themselves
- Pro: every later session of that prompt reads it from the cache.
- Con: one more short call for each agent, before its first word of the game.

## Decision

C, for the models that read their prompt from the input. The key is a hash of the model and the prompt, so a table opened again finds the same cache. The reading is repeated after 20 minutes: OpenAI promises 30, and on the ChatGPT sign-in a prompt nobody touched was still cached after 10 and 20 minutes and gone after 35 and 60 (Sol, one read each, 2026-12-30). It waits 5 seconds at most and its failure costs nothing but the cache. A model that caches its instructions by itself gets the shared key only.

## Consequences

About 14% of a game's cost, by the two games' records. The first word of each agent in a game comes later by one short call; every later scene opens faster, since its prompt is not read again. The sessions of one agent carry the same `session-id` to OpenAI. In a live all-AI game of five scenes all 24 openings after the first reading came from the cache (2026-12-30).

## Revisit when

The ChatGPT sign-in takes breakpoints, or a live game shows an opening that is not read from the cache.

## Sources

`tasks/continuous-improvement/AGT-214.md`; OpenAI's guide *Prompt caching* (developers.openai.com); AGT-198.
