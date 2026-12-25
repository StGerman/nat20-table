# 0159. The human may turn the adventure down, and a companion may go their own way

- **Status:** Accepted
- **Date:** 2026-12-25
- **Decided by:** Stas, project thread, 2026-12-25 13:46Z: «Да это то что надо но я бы разрешил им уходить и запоминал где они, пусть делают свои дела я только за»

## Context

On 2026-12-24 (run `the_silent_mill-2026-12-24T18-49-34-554Z`) Stas told the reeve no. His three companions left for the mill, he asked for an inn, and the table had nowhere to take him: one exit in the scene, an ending only in the last scene, and prompts that send everything back along the exits. The game stood until its time limit.

The table plays one scene at a time, with the human in it. The engine drops for good a party creature that a scene load leaves out, so a companion cannot be taken out of a scene and put back.

## Options

### A. A companion argues once, then follows the human
- Pro: the party never splits, and nothing has to be kept.
- Con: a companion who came to save the girl gives her up at a word (0144 calls that no player).

### B. A companion may leave, and is played where they are
- Pro: their choice has its full weight.
- Con: a second scene beside the human's, which the engine and the table cannot play, with the human watching.

### C. A companion may leave, and the table keeps where they are (chosen)
- Pro: they stay a player with a will, and the human's evening stays the human's.
- Con: their player has no turn until they return.

## Decision

C, and the human's no is taken the first time it is said. A companion leaves only by their own word and only out of a fight. The table keeps where they went and what for, and gives them no turn, no news and no place on the human's screen until the Narrator, a new scene or a fight brings them back. Nothing the engine would have to roll happens to them meanwhile. When the human has turned the adventure down and says it ends there, the Narrator may end it in any scene.

## Consequences

- Tools `companion_leaves` and `companion_returns`, and `refused` on `end_adventure`; only at a table with a human, and not on the road, where the journey moves the party. The engine contract is unchanged.
- The refusal and the leaving are in `prompts/dm.md` (pacing) and `prompts/player.md` (character, team).
- Scenes owe a way to say no: Story-space 23 (studio #19), and the Mill's green (studio #18).
- A world to walk out into, with the Mill as one offer in it, is a milestone of its own (AGT-195).

## Revisit when

A game shows the human left alone for long because every companion went away, or the table can play two places at once.
