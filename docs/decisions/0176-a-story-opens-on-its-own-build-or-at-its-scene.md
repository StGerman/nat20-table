# 0176. A story opens on its own build, or at the start of its scene

- **Status:** Proposed
- **Date:** 2026-12-29
- **Decided by:** Stas put saves into v1 (card, 2026-12-29 21:39Z). How a save works is Claude's proposal, waiting for him

## Context

A story the player left has to live without a limit and survive a server failure, in the cloud and on a Mac. A table keeps its game in memory only. The engine can be rebuilt exactly from its log: Stas's whole Mill of 2026-12-28 in 6.4 s, on another machine than it was played on. But only by a build with the same rules: of 6 runs 4 to 10 days old, today's main replays none. We merge every day, and the player's app updates itself.

## Options

### A. The exact save on the story's own build, and a scene save every later build can open
- Pro: nearly always the player is back at the very turn, with the same dice to come.
- Pro: no merge, retired build or new app can lose a story; the worst case is one scene played again.
- Con: two kinds of save, and the images of saved stories have to be kept.

### B. Only the exact save, with the build kept for ever
- Pro: one kind of save.
- Con: a build with a security hole or a bug that stops the story can never be retired, and once the app stops speaking its wires the story is gone. "Without a limit" would not be true.

### C. Only the scene save
- Pro: the least work, and nothing to keep.
- Con: every break costs the scene. Vera, on losing a scene after a week: "I would have closed it there."

### D. Every later build replays the old log
- Pro: old stories get new fixes.
- Con: no merge could change what an old game did, in rules or in content. The runs above show ours do within days.

### E. The table as a state machine saved at every model call (the rest of CON-93)
- Pro: nothing is lost, not even the beat in hand; the way to a serverless table.
- Con: rewrites the loop, for one beat after a crash; and it still opens only on its own build.

## Decision

A. The table saves after every beat. A story opens on the build it was played on; if that cannot be, on today's build at the start of the scene it stopped in.

## Consequences

- "A Machine lost with its host ends its game" and "thirty minutes with no phone ends the table" (0141, 0140) no longer hold once this is built.
- The scene save is a contract that only grows, with a fixture for each release that every build must open.
- From v1.0 the seat and agent wires only grow within a version, both sides pass over what they do not know, and they compare the version, not the hash. The hash check stays until that is built.
- A pack offered to players keeps its scene ids.
- Fly keeps an image only while a Machine uses it, so each image with saved stories has one stopped Machine.
- An agent's new session is told this scene's lines, which it is not today.
- CON-93 keeps only the serverless table.

## Revisit when

More than one opening in twenty in the cloud falls back to the scene's start, or a kept image costs more than its stories are worth.

## Sources

`docs/design/saves-design.md` (§2 the measurements), CON-93, decisions 0140, 0141 and 0175 (table #1137), Fly's [note on how long images are kept](https://docs.fly.io/blueprints/using-base-images-for-faster-deployments).
