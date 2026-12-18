# 0146. The player's own lines outlive the run, on a page the player can open

- **Status:** Proposed
- **Date:** 2026-12-18
- **Decided by:** Stas (thread, 2026-12-18 17:47Z: «Л1. Кто делает отметку. А · Л2. Чья страница. А · Л3. Кто её видит Б · Мы не можем закрыть потому что нам нужны реальные игроки для тестирования а не я как автор игры»); on merge. Lev proposed. Refines [0034](0034-agent-memory-per-run.md).

## Context

Story-space 15, "Know your players", reached the bible on 2026-12-18, with Astr's criterion: after five adventures with the same Narrator the player feels they have long played together, because the Narrator knows which story this person will want to play. Decision 0034 ends all agent memory with the run. Checked in the code: a later scene gets the Narrator's summaries and `remember` notes (`ModelDm::seed`); a later adventure gets only the roster, and `ModelDm::new` starts empty. The bible forbids giving the human an archetype, and the Narrator never infers what the human's character feels.

## Options

### A. Nothing about the human crosses a run (0034 as it stands)
- Pro: nothing to build, nothing kept about a person.
- Con: the rule lives in one session's prompt, and the fifth adventure meets a stranger.

### B. The Narrator's notes and summaries cross the run (the plan in AGT-22)
- Pro: uses records that already exist.
- Con: they are a model's prose about one world, stale in another pack; about the human they are a model's sentence about a person, which is the label the bible forbids.

### C. The human's own lines cross the run (chosen)
- Pro: every word kept was typed by the human or stamped by code, so no verdict on the person is stored and the page can be shown to them; the three verbs of the rule (starts, returns to, pursues after failure) are counted, not judged.
- Con: the Narrator must make one mark in play, which it may forget; a new file kept with the person; a view and a strike to build.

## Decision

C, with Stas's three answers:

- **The mark is made in play (1A):** the Narrator names the lead through `remember`, and the table stamps the human's line, the place and the engine's check result. Not one wake at the adventure's end (1B).
- **The page is the person's (2A),** whatever hero or party they play. Not the party's, in the roster (2B).
- **The player may open their own page between adventures and strike a line (3B).** Not the Narrator alone (3A).

The design is not closed on the author's play: its closing rows are played by real players who are not Stas.

## Consequences

- 0034 still holds for what agents write: the Narrator's notes and the companions' notes last one run. What outlives the run is the human's own lines.
- AGT-22's part about the human becomes this design; its part about the companions' notes stays open.
- No engine wire change. `remember` gains an optional `lead`; the transcript's `memory:dm` record gains an optional `lead`; a page file; two operations beside the account for the owner's view, with an owner-only view type that has no check result (Rule 3); one event to the human's seat when an adventure's end adds an entry.
- The page is personal data: kept under the account and deleted with it (decision 0141).
- New words on a player's screen, which go to Vera before they are built.
- The design can be built and reported before Friends and Family, and closed only there.

## Revisit when

A real player's five evenings fail the test for a reason the page cannot fix; a trace shows the Narrator narrowing a player to what they did before; or Vera or a real player reads the open page as being watched.

## Sources

- `docs/design/narrator-knows-the-player.md` (records §3, rules §4, decisions §11, exit rows §12).
- `bible/commandments.md`, Story-space 15; `bible/player-archetypes.md` ("The human is never given an archetype").
- Decisions 0034, 0140, 0141, 0144; task AGT-22.
