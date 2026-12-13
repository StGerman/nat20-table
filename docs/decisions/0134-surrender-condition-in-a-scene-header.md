# 0134. A scene header may carry the surrender condition, and the table sends it

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Stas, 2026-12-12 17:53Z, in the pack's thread (table #721): "ok" to the recommendation that the surrender condition may sit in the scene header. Lev Neiman recommended it as §16 item 10 of the draft Stas answered (commit 36fb3ebd; Zoya's board in design §17.2 backs that item); the decided rule now sits in `docs/design/the-godmother-system-design.md` §3 question 16. He wrote this record afterwards, at the third review round's ask (design §17.8 item 9). The record stays Proposed until Stas's `/lgtm` on table #721.
- **Refines:** [0115](0115-a-scene-is-text-the-narrator-stands-it.md), which it does not rewrite: every other term of a fight stays the Narrator's, and a header without the condition plays as 0115 has it.

## Context

Decision 0115 split a fight in two. Its terms are text: the Narrator reads them and sends them with `start_fight` before Initiative. Its deeds are data: the table sends the header's `on_end` with `start_fight`, never from the Narrator's words. A surrender deed stands on both halves at once. Facts checked on HEAD 41fa95ac, whose crates are main's (5cecc6a):

- `start_fight` already carries `surrender: Option<SurrenderCondition>` beside `on_end` (`crates/nat20-api-contract/src/envelope.rs`). The type is the scene file's: the creatures that give up together, and one or more triggers (at most N standing, a share of Hit Points, a leader down; `scene.rs`).
- The Narrator's `start_fight` tool describes its `surrender` argument as "Who may give up and when, as the scene's text says. Without it nobody surrenders in this fight." (`crates/nat20-table/src/agents/dm.rs`).
- The Mill yard's header has an `on_end` rule `when: surrender` that writes `snitt_yielded`. The condition, one of the seven left standing, is a sentence of the scene's text (`scenarios/the_silent_mill/scenes/s3_mill_yard.md`).
- So when the Narrator sends no surrender term, no surrender ever becomes available, the header's `surrender` rule can never hold, and the fight can only write its `won` deed. Nothing refuses and nothing logs the miss.
- In the Godmother two deeds stand on that term, and each opens a decision: `bald_hill_yielded` opens the promise in scene 4, and `nell_yielded` opens the dawn's decision about Nell (design §2, §5.1). One forgotten argument takes a vote out of the pack, and the record shows only a fight fought to the end.
- Fight 2's condition is exact: a leader down, the leader the Godmother, every hostile giving up (design §7.4).
- Zoya's board of 2026-12-12 on a surrender term the Narrator forgets: Story-space 1, "what they decide stays in the world, not in the DM's memory" (design §17.2).

## Options

### A. The Narrator's term only, as 0115 has it
- Pro: nothing to build, and one home for every term of a fight.
- Pro: the Narrator can fit the surrender to a fight nobody wrote.
- Con: a deed the header promises is reachable only if the Narrator remembers one argument. The miss is silent, and the player pays for it in the next scene with a choice that is never offered.
- Con: the condition can differ between two runs of one scene (0115's own con), which a scene whose later decision stands on it cannot afford.

### B. The header may carry it (chosen)
Where a header's `on_end` has a `surrender` rule, the header may also carry the surrender condition, in the scene file's own type. The table sends it with `start_fight`, as it sends `on_end`, and the header's replaces any the Narrator sent. A header without it plays as A.
- Pro: a surrender deed a later scene reads no longer depends on the Narrator's memory, and the condition is the same in every run.
- Pro: no change on the wire is expected. The field is there; only who fills it changes.
- Pro: the Mill yard, and every scene written under 0115, loads and plays unchanged.
- Con: one term now has two homes. An author has to know which one a scene uses, and a header that leaves the condition out still has A's silent miss.
- Con: a condition in data cannot bend to a fight the Narrator stood differently, and the header is written before the Narrator has given the nameless foes their handles (open at build, below).

### C. The header must carry it
A header whose `on_end` has a `surrender` rule and no condition is a load refusal.
- Pro: no surrender deed anywhere depends on the Narrator's memory, and a load check holds that.
- Con: every text header with a surrender rule must gain the condition in the same PR. On main that is one file, the proof copy `s3_mill_yard.md`, and the tests that read it; the Mill's own replay starts from `s3_mill_yard.json`, where the server already refuses a surrender rule with no condition (`encounter_terms_problem`). The cost is small.
- Con: it rewrites 0115 for every pack, on the evidence of one pack that is not written yet: the surrender stops being a term the Narrator may fit to the scene.

## Decision

B. It puts the condition in the record exactly where a later reader depends on it, and costs an older scene nothing. A leaves two votes of the Godmother on one argument of one tool call. C is cheap on main (one proof file), but it turns a term 0115 gave the Narrator into a load refusal for every pack before any run has shown that a 0115 scene lost a deed this way.

What stays the Narrator's: calling the surrender while the condition holds (the engine never calls one on its own), surprise (but for the one term a read may set, design §4.2 rule 4), early ends, and who stands where.

## Consequences

- The rule, as a test could check it: for a scene whose header carries the condition, the `start_fight` the table sends carries the header's condition whether or not the Narrator sent one. For a scene whose header does not, it carries the Narrator's or none, as on main.
- Contract: no change expected. `start_fight.surrender` exists; I re-read the field and not the server's handling of it. If the implementing thread finds the server must tell the two senders apart, that is a contract change under Rule 1 and this record comes back.
- Visibility (Rule 3): the condition is scenario data, DM only, as it is today. No player view changes.
- Rule 4 is untouched: the engine evaluates the condition after every turn, and the Narrator decides whether to call the surrender while it holds.
- The text-scenes design's sentences "the Narrator reads them from the text and sends them once" (§3.4) and "the Narrator's tool carries the first three" (§4 item 2) are refined for such a scene, for the surrender term only. That design is not edited here.
- The scene's text keeps its sentence on how the fight can end. The Narrator still has to know when to call the surrender.
- Used by both fights of the Godmother (design §7.4). Built in the table half of T2 (design §13), which waits on CON-55.
- A proposed exit row for T2 (design §15 row N14), Yan's to number. Lowest layer: a test with no model. A text scene whose header carries the condition is played by a scripted Narrator that sends no `surrender`: the condition holds when its trigger does, the surrender is taken, and the header's surrender deed is written. The Mill yard, with no condition in its header, plays as on main.
- Not covered: a Narrator that does not call the surrender while it holds. The fight ends as a win and the player loses the choice behind the yield (design §10, §14). That risk stays the pack's.

Open at build (T2). None reopens the decision; each is a rule the implementing thread settles in its PR.

1. How the header names the creatures that give up. Nameless foes get their handles when the Narrator places them, after the header is written. The design's fight 2 says "every hostile listed". My reading, not a decision: the header carries the triggers, a leader is a person of `here` named by id, and the table fills the creatures from the fight's hostile participants.
2. Which fight of the scene gets the condition. `on_end` goes with every fight and is read only at the win that clears the scene; a condition's creatures must be participants, so it cannot go with every fight. Proposed: with the `start_fight` whose participants include every person the condition names, as `held` goes with its holder (design §6 rule 2).
3. Whether the Narrator's tool still shows its `surrender` argument in a scene whose header carries the condition. Either way the header's is the one sent.
4. The header key's name, and whether a condition in a header whose `on_end` has no `surrender` rule is a load refusal.
5. Who must be among the yielded. Design §7.4 writes `yielded: [nell_hale]` in fight 2's header, but main's text header has no such key and sends an empty list, so any surrender counts (`crates/nat20-table/src/pack/text_scene.rs`). T2 adds the key, or the dawn's choices about Nell carry `unless: killed_nell_hale`; otherwise a dead Nell can still write `nell_yielded`.

## Revisit when

- A trace finds a fight whose header had a `surrender` rule and no condition, where the Narrator sent none and the deed could not be written: then C, with the condition added to the proof copy of the Mill yard in the same PR.
- A pack's surrender cannot be said in the type's three triggers: that fight stays the Narrator's term and its text says so; a second such fight reopens the type.
- 0115's own "Revisit when" sends a fight's terms back to a generator (its option A): this record goes with it.

## Sources

- `docs/design/the-godmother-system-design.md` §3 question 16, §7.4, §8, §10, §13 (T2), §17.2, §17.8 item 9.
- `docs/design/text-scenes-design.md` §3.4, §3.5, §4 item 2; decision 0115.
- `crates/nat20-api-contract/src/envelope.rs` (`StartFight.surrender`, `on_end`), `scene.rs` (`SurrenderCondition`, `SurrenderTrigger`, `EndWhen`); `crates/nat20-table/src/agents/dm.rs` (the `start_fight` tool); `scenarios/the_silent_mill/scenes/s3_mill_yard.md`.
- Stas's decisions of 2026-12-12, 17:53Z, in the pack's thread (table #721).
