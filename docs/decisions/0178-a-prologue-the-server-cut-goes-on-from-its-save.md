# 0178. A prologue the server cut goes on from its save

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Stas, card, 2026-12-30: "Продолжать с сохранения". Claude recommended it, on Yan's finding while writing the rows of the prologue's party (table #1166).

## Context

Decision 0169 (item 9 of the design's §10) answered what happens when the server ends a run in the middle of the prologue: that hero starts the prologue again, clean, a named exception to Guardrail 7 for the first build. Stas chose it on 2026-12-28 for one reason, written in the design: a resume would restore the record and not the Narrator's notes, and scenes 3 to 6 lean on those notes.

A day later decision 0176 was accepted and built (CON-146 to CON-149, on main): a story is saved after every beat and opens where it stopped, or at the start of its scene when the rules have changed, and each agent's new session has its notes, the summaries of the scenes before and what was said in this scene. The reason for the exception is gone, and the two decisions say different things about the same story: by 0176 the cut prologue is in the player's stories and opens; by 0169 it is thrown away.

## Options

### A. A story its save opens goes on; the clean start is for a prologue begun anew or whose save is gone
- Pro: one rule for every story. The prologue is the first hour of the game, where a lost evening costs the most.
- Pro: nothing to build for it. The clean start of H2 stays for the two cases that still need it.
- Con: a prologue that opens at the start of its scene opens with a rested party (0176), as any pack does.

### B. Always the prologue again, as 0169 item 9
- Pro: no case where a resumed evening plays on a record the Narrator half remembers.
- Con: the game would keep every story but its first one, for a reason that no longer holds.
- Con: code that deletes a save the player can see in the list of stories.

## Decision

A. It takes back the exception to Guardrail 7: the prologue is saved and opened as every other story.

## Consequences

- Supersedes item 9 of decision 0169's answers, and nothing else of it.
- Design `docs/design/prologue-party-and-handoff-design.md`: H2, §10 item 9 and exit row e say it; PR 8's row (CON-155) builds the clean start only for a prologue begun anew or one whose save is gone.
- A hero whose prologue was cut and whose save was deleted (0176: a save today's build cannot read) is offered the prologue again, from the book's level 1 hero, with nothing of the cut run.
- A player who starts a new prologue for a hero whose cut prologue is still among the stories gets a clean one, and the new save replaces the old.
- The hand-off's condition does not change: `then` starts the Mill only after a prologue that ended (H3).

## Revisit when

A prologue reopened from its save plays wrong in a live run: the Narrator contradicts what the afternoon settled.

## Sources

Decisions 0169 and 0176; `docs/design/saves-design.md` §5; `docs/design/prologue-party-and-handoff-design.md` H2 and §10; `tasks/own-hero/CON-155.md`.
