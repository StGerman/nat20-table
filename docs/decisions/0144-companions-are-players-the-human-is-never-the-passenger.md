# 0144. The companions are players, and the human is never the passenger

- **Status:** Accepted
- **Date:** 2026-12-18
- **Decided by:** Stas, project thread, 2026-12-18 13:39Z: «Это 100% игрок только синтетический и решения AI должны быть так-же обслуживаться мастером как решения игрока с другой стороны мы хотим что-бы именно игрок получил удовольствие от игры и ИИ может стать пассажиром а человек нет»

## Context

Two of Stas's games on *The Silent Mill* showed the table defending its story from the player.

- 2026-12-18, the green: he played his fighter as "the herald of the Hollow King". The Deception check failed (r5), the reeve answered once, one companion apologised for him to the reeve, another told him to stop frightening people, and the talk went back to the missing girl. Nothing came of the claim, and the reeve never made his offer.
- 2026-12-17, the cellar: he chose to leave the captive goblin tied. The Narrator asked him "does Bren leave him tied or agree with them?", he answered twice, and two companions untied the goblin anyway; it was narrated as done. In the yard the goblin, pressed with no check, twice answered "inside I'll tell", as the scene's text told it to, and inside it never told.

Astr's review of both records, her own draft of the same rules (table #822 to #828) and the argument about them are in the thread; this decision and the rules that follow it are the joint version. Before this decision nothing said what a companion is: the players' prompt told them to "go with what the party decides", which at a table of one human and three AI players means what the AI players decide.

## Options

### A. A companion objects once and then follows the human
- Pro: the human's word always stands; simple to prompt and to test.
- Con: the companions stop being people. "A feeling won't fray a rope", the best line of either game, comes from a companion who did not follow.

### B. The companions are the Narrator's characters travelling with the party
- Pro: one rule for everyone the table does not play; they support and never decide.
- Con: they are seated as players, with their own sheets, turns and tools, and Stas rejected it: they are players.

### C. The companions are players, and only the human must never be a passenger (chosen)
- Pro: a companion keeps a will of their own, and the Narrator serves it as it serves the human's; the one asymmetry is whose game it is.
- Con: clashes between players have to be put to the human and, unsettled, to the dice; that is a rule in the prompts today and wants the engine's help later.

## Decision

C. A companion may act against the human's wish, in the open: they say what they are about to do, the human gets a move before it is told as done, and an unsettled clash is rolled. A count settles only a company vote the table was told is a vote (bible, Story-space 1). Where there is room to leave at the table, a companion leaves it to the human.

## Consequences

- The bible says it in two places: Story-space 10 to 15 for the DM (`bible/commandments.md`: follow the player's lead, nobody knows the script, leave room to intervene, attention belongs to the character, a roll needs a stake, know your players) and the players' book for the companions (`bible/players.md`).
- `prompts/dm.md` (pacing, social-scenes), `prompts/player.md` (team) and the players' frame in `crates/nat20-table/src/agents/player.rs` carry the same rules to the table. Task AGT-185.
- No roll decides what a player's character believes or agrees to, a companion's included. A clash that neither gives way on is one character physically stopping another's act, rolled as far as the engine supports it; a contest between two party members in the engine is owed.
- Each companion's personality card says what its player plays for ("What I play for", from table #829), and the raised hand reads it: the line the human throws out is taken up by the companion whose taste it fits.
- Owed after this: a record of claims that outlives the adventure (`docs/design/witnesses-and-promises.md`).

## Revisit when

A game shows the human outplayed by the companions' agreement again, or the companions gone so quiet that Vera reads them as furniture.

## Sources

- The two records: project files `hollow-king-scene-20261218T135902-20fc.md` and `captive-scene-20261218T135902-39f7.md`; run folders `the_silent_mill-2026-12-18T12-37-51-263Z` (local) and `the_silent_mill-2026-12-17T22-13-21-012Z` (nat20-runs 82b73c6).
- Astr's review and the reply to it: project file `reply-to-astra-20261218T135902-5097.md`.
- The comparison with the Dungeon Master's Guide, in our own words: Claude Doc "Рассказчик против руководства мастера: чего не хватает".
