# 0165. Dina reads the suggester scene by scene, off the table

- **Status:** Proposed
- **Date:** 2026-12-26
- **Decided by:** Stas asked for it in the thread "Suggest three moves at the table", 2026-12-26 12:31Z: "teach Dina to review and check the suggester after every scene, we need to know more about how it works". Where she reads (B below) is Claude's reading of it; accepted on merge
- **Extends:** [0110](0110-narration-judge-is-a-dev-process-agent.md), which gave Dina the narration

## Context

The suggester offers the human three moves at each open question out of a fight (AGT-181). `suggestions.jsonl` says what was offered and what was sent, and code counts it. The counts can't say whether a row was any good: in the first live scene Vera found rows that spoke to a missing person, helped someone who never asked and came back question after question. She found them by reading the rows one question after another. A game of the Mill has 32 to 35.

What a reader needs is in the run folder as the game goes on: each question's message in `inputs.jsonl`, the rows and the answer in `suggestions.jsonl`, each written when the question closes.

## Options

### A. More checks in code
- Pro: free, the same every time.
- Con: length and shape are checked already. "Speaks to someone who left" and "the same move in other words" need a reader.

### B. Dina, over the run folder, each scene once it is over
- Pro: no call on the player's ChatGPT plan, nothing added to the table, no new agent.
- Pro: she can read a scene while the next one is played, or all of them after the game.
- Con: somebody has to start her; nothing at the table waits for her or changes by itself.
- Con: she will miss some and invent some, as with the narration.

### C. A judge at the table after each scene
- Pro: every game is read, and the next scene's rows could answer what she found.
- Con: calls on the player's plan, a second model at the table with a view of the first, and a prompt that changes in mid-game: no two scenes could be compared.

## Decision

B. Dina reads each finished scene from the run folder, flags the rows that are wrong on the page the suggester itself read, sets every answer the player gave in own words against the rows that were offered (the same move, or one no row had), and leaves a note of two or three sentences on how the player used them. Her flags are highlights, as in 0110. Decision 0156 stands: no agent at the table reads the record or hears that a line was suggested.

She reads the suggester on Sonnet, not on Haiku as the narration. Both read the first live scene (the Mill, 13 questions, rows at 6) with the same rules: Haiku flagged 4 rows, all rightly, and passed over the help offered again and again to a miller who never asked, which is what Vera had complained of first; Sonnet flagged those 4 and 4 more, that one included, and one of them ("no row answers the offer") is arguable. One reading took 25 to 60 seconds.

## Consequences

- `nat20-dev suggestions <run> --scenes` lays out the finished scenes she has not read; `--answers` reads hers back and writes `suggestion-check.jsonl`. Her rules are `crates/nat20-devkit/src/dina/moves.md`.
- `nat20-dev suggestions <run>…` counts her flags and how the player's own moves met the rows beside each version of the prompt, so two prompts can be compared over real games. A prompt is still never chosen by how many rows were taken.
- A thread that follows a game with a human runs `/dina moves` after each scene; a run analysis runs it once, after `/dina check`.

## Revisit when

- Vera or Stas finds a bad row in a scene Dina passed, or most of her flags are dismissed; or
- the suggester's prompt should change by itself from what she finds.

## Sources

- `docs/design/agent-harness-design.md` §3.3; `docs/design/judge-agent-design.md`
- Table #1021, #1022, #1038
