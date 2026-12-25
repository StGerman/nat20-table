# 0161. The Narrator's line streams from his own call

- **Status:** Accepted
- **Date:** 2026-12-26
- **Decided by:** Stas asked for the streaming first, before the app's word-by-word text (project chat, 2026-12-26: «Сначала стриминг и вывод по словам через него»). How the table does it is Claude's proposal, built in table #980. It replaces one part of [0123](0123-agent-turns-on-rig.md) and its design: F31, the narration preview, is not a side agent.

## Context

The TypeScript table showed the Narrator's words while he wrote them (F31, the seat's `preview`). The Rust table did not: it read a call to its end and sent the finished line. The harness design planned the preview as a side agent, a model call of its own beside the turn.

A line may not reach the player before three things are known: whom it is for, that the narration guard passes it, and that nothing else in the same reply changes what is true. The arguments of a call come as JSON cut anywhere, with the keys in the order of the request's schema, which we send sorted.

Over 495 recorded one-call narrations the first payload came after 1.6 s and the last after 3.7 s (medians), so streaming brings the first words forward by about 1.7 s at most.

## Options

### A. A side agent writes the preview
- Pro: the turn's own code stays as it is.
- Con: a second model call for every line, on the player's plan, and its words are not the ones that are told.

### B. The turn's own call, word by word
- Pro: the first word shows soonest.
- Con: the guard judges a text; half a sentence can pass and its end be refused, with the start already read.

### C. The turn's own call, a whole sentence at a time (chosen)
- Pro: no extra call, the same words, and every sentence shown has passed the guard with all that stands before it.
- Con: the first words wait for the first full stop; with the app's speed at "at once" the text comes in sentences and not in words.

## Decision

C. `ToolSet::writing` hands a tool its arguments while they are written. The Narrator's seat shows a `narrate` to everyone that no call but `remember` comes before in the same reply; anything else waits for its end. `narrate`'s `to` is now `audience`, so it is written before `text`. A refused line is taken back only when no other takes its place, and a turn that was cut shows nothing more. The companions' lines are not streamed: they are short.

## Consequences

- The seat's wire is unchanged: `preview` was already in it.
- The finished line is judged and logged as before. What was shown early is not in the transcript, only in the record of what the seat was sent.
- The app writes the text out at the player's speed (nat20-app, design decision 46), so at 360 words a minute the reader sees an earlier start and no pause between sentences.

## Revisit when

The first sentence often takes longer than the rest of the line, or a companion's line grows to a paragraph.
