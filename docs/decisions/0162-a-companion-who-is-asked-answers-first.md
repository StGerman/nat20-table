# 0162. A companion who is asked answers for themselves

- **Status:** Proposed
- **Date:** 2026-12-26
- **Decided by:** Stas, by `/lgtm` on this record's PR. The choice is Claude's proposal from the review of the Mill of 2026-12-25 (thread "Try Sol for the Narrator").

## Context

In the Mill of 2026-12-25 (run `the_silent_mill-2026-12-25T21-20-39-311Z`) Stas played Torva. Twice the Narrator closed on a question to a companion: «Кит, сколько … ты передаёшь?» and «Брен, сколько ты отсчитываешь Киту и Ильзе?». Out of a fight the loop asks the human first after every narration, so the box under Bren's question invited Torva to answer it. Bren got the floor only after Torva's line.

The same happened at a surrender. Snitt yielded, and Stas wrote «Кит, решай ты» twice. Only the human's words could settle the offer, so the table woke the Narrator and never Kit, and the fight ended only when Stas accepted it.

Decision 0144 gives the human a move before a companion's act is told as done. Decision 0062 lets the human vote first on a card. Neither is about who answers a question put to someone by name.

## Options

### A. A prompt rule only: the Narrator closes on the human
- Pro: no code.
- Con: a rule is kept most of the time, and each miss is the bug Stas saw. It does nothing for the surrender, where no companion can be asked.

### B. The companion answers first, then the human moves, then the Narrator resolves both (chosen)
- Pro: nobody speaks for another hero. The human hears the answer and can still object before anything is done, so 0144 holds.
- Con: the human waits for one more model call after such a narration, about 5 to 15 s, and `floor.rs` reads one more thing in the Narrator's text while AGT-178 means to move who speaks next into prompts.

### C. The companion answers and the Narrator resolves it at once
- Pro: the scene moves on without a word from the human.
- Con: a companion's act is told as done before the human has a move, against 0144; two model calls before the human may type.

## Decision

B, with A's rule in the Narrator's prompt so that it is rarely needed.

- **A question at the end of a narration.** When the Narrator's last sentence is its own question and speaks to an AI player by name, that player gets the floor before the human is asked for a line. A question inside a person's quoted words, a question that names the human's character too, and one set with `ask_human` stay the human's.
- **A surrender left to a companion.** When the human's typed answer names a companion who is conscious, that companion is asked whether it was left to them, and answers `SPARE` or `FIGHT`. The table does what they said. When the words name several, each is asked in turn until one decides. When they were only spoken of, or say neither, the Narrator reads the human's words as before.

The companion is never told which player is the human (decision 0156).

## Consequences

- At a table with no human nothing changes.
- The offer on the human's screen is unchanged: accept, fight on, or words of their own.
- Tested with no model: `table_loop::talk::tests::a_companion_the_narrator_asks_answers_before_the_human` and `table_loop::stall_tests::a_surrender_left_to_a_companion_is_theirs`.

## Revisit when

AGT-178 gives the floor to an agent instead of code, or a live game shows a companion answering a question the human wanted to answer.
