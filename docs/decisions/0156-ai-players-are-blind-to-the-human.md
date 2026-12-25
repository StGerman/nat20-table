# 0156. The AI players are not told which player is human

- **Status:** Accepted
- **Date:** 2026-12-24
- **Decided by:** Stas, project thread, 2026-12-24 07:28Z: «Нам нужен обратный тест тюринга! Мы можем дать правило слепоты на ИИ на живого игрока? ИИ не должен знать кто человек а кто нет? Разница только через движок если она вообще есть.» The way it is done (the Narrator alone still knows) is Claude's proposal in this PR, accepted with Stas's `/lgtm`.

## Context

The players' frame (`crates/nat20-table/src/agents/player.rs`) told each AI player that "a human and other AI players play the other characters", named the human's character, and gave the human four rules of their own: the table is theirs first, their hanging line is worth a raised hand, nobody waits for their answer, and the hand is asked "after the human's character acted". Stas's game of 2026-12-23 showed where that leads: in a fight 16 of 33 companion lines opened with "Bren", and outside it two thirds of the companions' addresses went to the character he played. He asked whether a companion would keep turning to Bren if he played Torva.

What an AI player needs from the table is the same whoever plays a companion. Two things differ, and neither needs the word "human": the Narrator tells the story to one character as "you", and that character's player answers when they like. Decision 0144 keeps its point (the human is never the passenger); only who carries it changes.

## Options

### A. Keep telling the players who is human
- Pro: the companions defer to the human by rule (0144), which the 12-18 games asked for.
- Con: they defer to a seat, not a player: they address, report to and wait on that character by habit, and a companion stops being the player 0144 says it is.

### B. The AI players are blind; the Narrator still knows (chosen)
- Pro: every companion's game counts the same to the others; the frame says only whom the Narrator tells the story to. The human's place first is kept where it can be kept fairly, by the one who runs the scene (`prompts/dm.md`: take up what the human brought first, ask before a companion closes their way).
- Con: no companion yields to the human by rule any more; the room the human gets comes from the Narrator and from the rules every player has for every companion ("leave it to them", "one of you taking it up is enough").

### C. The Narrator is blind too
- Pro: a full reverse Turing test: nobody at the table knows.
- Con: the Narrator has to ask the human and wait for their words, maps their typed lines to options, and offers them the surrender; it cannot do that blind.

## Decision

B. The players' frame never says whether a companion's player is a person or an AI, tells each player never to guess or speak of it, and gives every companion the rules the human had alone (a line left hanging, nobody waits for an answer). A human at the table changes one sentence of the frame: whom the Narrator tells the story to as "you". The Narrator keeps knowing who is human.

## Consequences

- `player.rs`: the frame is the same at a table with a human and one without, but for that sentence; a table test with no model holds it, and holds that no prompt says "human" or "AI player" (AGT-190).
- A player's tool refused during a surrender offer no longer names whose answer it waits on.
- The bible's players' book (`bible/players.md` in nat20-studio) spoke of "the human" in rules 1 to 6; studio #16, on Zoya's read, turns them into rules toward any other player.
- Still visible to a companion: the "you" of the narration, the human's own words, which read as a person's, and the order on a card, where the human gives their word first (0062). That is the reverse Turing test itself.

## Revisit when

A game with Stas shows the human outplayed or left out by the companions' agreement again (0144's signal), or a companion still turns to the "you" character by habit.

## Sources

- Stas's game of 2026-12-23 and its talk review: project thread "Разобрать диалоги вчерашней Мельницы", table #901.
- Decision 0144.
