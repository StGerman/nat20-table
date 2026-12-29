# 0176. A story opens where it stopped, or at the start of its scene, and old builds are not kept

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Stas put saves into v1 (card, 2026-12-29 21:39Z). In the thread (22:25Z) he dropped the kept builds: «Говорим версию сборки и удаляем сейвы если сломали обратную совместимость до v1 она нам не нужна», and took the scene that starts again: «Ок». He accepted the design at 22:47Z, dropping four smaller things (design §12)

## Context

A table keeps its game in memory only, so a stopped server or 30 idle minutes end a story. The engine can be rebuilt exactly from its log: Stas's whole Mill of 2026-12-28 in 6.4 s, on another machine than it was played on. But only by a build with the same rules: today's main replays 6 of 7 runs up to 3 days old and none of 6 runs 4 to 10 days old. We merge every day.

## Options

### A. Today's build tries the very turn, then the start of the scene; a save it cannot read at all is deleted, and the player is told the version
- Pro: one build runs everywhere, and nothing old is kept or patched.
- Pro: an ordinary change of the rules costs a scene, not the story.
- Con: a story left for a week will often open at its scene's start. Vera, on that: "After a week I would have closed it there."
- Con: a story can be lost to a merge.

### B. As A, with the build of every saved story kept
- Pro: nearly always the very turn, however old the story.
- Con: old images to keep, and wires that an old table and a new app must both read for years. Compatibility is not needed before v1 (Stas).

### C. Only the exact save
- Pro: the least to build.
- Con: by the runs above, a story would last about a week.

### D. Only the scene save
- Pro: one kind of save.
- Con: every locked phone costs the scene.

### E. The table as a state machine saved at every model call (the rest of CON-93)
- Pro: nothing is lost, not even the beat in hand.
- Con: rewrites the loop, for one beat after a crash.

## Decision

A, until v1.0. Whether old saves are kept readable after v1.0 is not decided.

## Consequences

- "A Machine lost with its host ends its game" and "thirty minutes with no phone ends the table" (0141, 0140) no longer hold once this is built.
- "A story lives without a limit" means no limit of time. A merge can still end one.
- A change that old saves do not survive raises the scene save's format number. It needs no migration. Only that number deletes; no error does.
- A scene that starts again starts with a rested party: the scene save is today's roster, with no Hit Points and no spent spells.
- The seat and agent wires stay compared by hash.
- An agent's new session is told this scene's lines, which it is not today.
- CON-93 keeps only the serverless table.

## Revisit when

v1.0 is about to ship, or a friend loses a story to a merge.

## Sources

`docs/design/saves-design.md` (§2 the measurements), CON-93, decisions 0140, 0141 and 0175.
