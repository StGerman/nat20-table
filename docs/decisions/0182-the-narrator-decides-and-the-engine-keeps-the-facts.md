# 0182. The Narrator decides, and the engine keeps the facts

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** the scope is Stas's (project thread, 2027-01-01: places 1 to 5 of the list let go, the SRD's Disadvantage against a Hostile creature kept; Advantage from "a roll that worked or a fact of the engine", joined into one ground the same hour). The way it is done was Claude's proposal, and Stas accepted the design on 2027-01-02 (same thread). A foe runs on the Narrator's word, with no roll for courage, since the SRD has none (design F2).

## Context

The Narrator's model has grown stronger than the rails laid for it in the autumn. Stas, after his Mill of 2027-01-01: on the whole he would trust the Narrator much more often. Five places hold it to written text: the ways between scenes and the end of the adventure; surrender, flight and deals in a fight; ready lines; the closed list of creatures; the rules of telling in the prompts.

Three of those rails are in code for a reason that is not about trust. A scene loads once because the engine would set it up afresh (MAP-64). A surrender needs a written condition because a Narrator that ends fights at will may end the one the party is losing (0021). No Advantage is granted because a model drifts toward granting success (Milestone 3 spec, D2).

## Options

### A. Loosen the prompts only
- Pro: days, not weeks; no contract change.
- Con: the refusals stay in the code. The Narrator would promise a way back or a surrender and be told no by the engine.

### B. Drop the gates and trust the model with the rest
- Pro: the least to build.
- Con: the dead stand up when the party comes back, and a fight ends because the model felt like it. Nothing in the record says why.

### C. The Narrator decides; the engine keeps what is true and is told why
- Pro: each reason above is met in itself: a scene is kept as left, a foe gives in for a reason that is on record or after a roll, Advantage needs a fact the engine checks.
- Con: engine work in three places (scenes kept, a check in a fight, foes leaving one by one), and a prompt that has to be compared live.

### D. As C, with a written condition no longer the engine's
- Pro: one way for every surrender.
- Con: 0134 took that call out of the Narrator's memory because it was forgotten. Trust does not cure forgetting.

## Decision

C, as `docs/design/trust-the-narrator-design.md` has it.

## Consequences

- It supersedes D2 of the Milestone 3 spec, and in 0021 only the clause that `end_combat{surrender}` needs the written condition. The condition stays as a guarantee; 0134 and 0158 (the quiet round that offers a truce) stand.
- MAP-64's refusal goes when scenes are kept; a caravan's road still loads afresh.
- A pack's list of creatures stops being the limit; the SRD's encounter budget is.
- Old scenes get one line each and keep their text, except the Mill, which is rewritten.
- Rows: `tasks/trust-the-narrator/`. What foes do in a fight and what the world remembers are not touched.

## Revisit when

- A live run shows fights given away (design T10), or a game that wanders with no end in sight.
- Places 6 and 7 of the list come up, or the world run ("design B") opens places outside a pack.

## Sources

Design `docs/design/trust-the-narrator-design.md`; decisions 0021, 0083, 0115, 0134, 0158, 0176; `docs/milestones/milestone-3-exploration-and-checks.md` D2; SRD 5.2.1, Influence and Combat Encounter Difficulty.
