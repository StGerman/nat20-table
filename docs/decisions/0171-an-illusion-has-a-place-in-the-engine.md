# 0171. An illusion has a place in the engine, and an arrow shows who noticed it

- **Status:** Proposed
- **Date:** 2026-12-29
- **Decided by:** Stas picked how the map shows it (2 A, a card in the project thread, 2026-12-29); where the place lives (1) waits for his `/lgtm`

## Context

A told spell leaves only its cast and a named effect on the caster (decision 0153). In Stas's game Kit's Minor Illusion sounded in a bush that exists only in the narration. The map could not show it, no tool could move the wolves to it, and the Narrator may not tell a walk the engine did not make. The wolves stood still after a successful check.

## Options

### 1. Where the illusion's place lives

#### A. A mark in the engine's scene
- Pro: it ends with the spell and the scene by itself; range is checked; creatures walk a real route to it; every view, AI players included, reads the same thing; the log shows it.
- Con: two DM commands, three events and one number in core.

#### B. A mark kept by the table alone
- Pro: smaller. The engine already moves a creature to a point.
- Con: the table would track the spell's end and range itself, a second copy of rules the engine owns; the engine's state, which AI players read, would not have it.

#### C. More anchors in the scene files
- Pro: no contract change.
- Con: a sound can be anywhere. It fixes one bush in one yard.

### 2. How the map shows who noticed

#### A. An arrow on the token's rim, pointing at the mark
- Pro: says who and where in one shape, standing still, without colour.
- Con: in some map tools such an arrow means a target; the name has to move away from it.

#### B. An ear badge on the token
- Pro: small and always in the same corner.
- Con: does not say where the creature looks.

## Decision

1 A and 2 A. The place is part of the game's state, not a drawing, and the arrow answers both of the player's questions at once.

## Consequences

The contract gains additive commands, events and a state list; the seat wire gains `marks`, so its hash changes and the table, the menu app and the phone are updated together. Fights stay as they are: scripted foes do not heed an illusion.

## Revisit when

Stas or a trace shows a fight where an illusion should have drawn a foe; or the Narrator leaves the mark unlaid in more than one cast of five; or the arrow is read as "is about to attack".

## Sources

`docs/design/illusion-on-the-map-design.md`; decisions 0083, 0115, 0153; `contract/protocol.md` §4.1, §4.19, §5.
