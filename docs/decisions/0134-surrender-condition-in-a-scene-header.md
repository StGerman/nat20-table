# 0134. A scene header may carry the surrender condition, and the engine takes the surrender

- **Status:** Proposed
- **Date:** 2026-12-12; redrawn in place 2026-12-13
- **Decided by:** Stas, twice. On 2026-12-12 17:53Z, in the pack's thread (table #721): "ok" to the recommendation that the surrender condition may sit in the scene header. Lev Neiman recommended it as §16 item 10 of the draft Stas answered (commit 36fb3ebd; Zoya's board in design §17.2 backs that item), and wrote this record afterwards, at the third review round's ask (design §17.8 item 9). On 2026-12-13 19:42Z, in the same thread, Stas decided the rest: when a header's surrender condition holds, the engine takes the surrender and the Narrator tells it, and the header gains `yielded` (design §0 item 5; «везде да»). That is option D below. It replaces option B, which this record chose on 2026-12-12 and which left the taking to the Narrator. Lev redrew the Options, the Decision and the Consequences on 2026-12-13, while the record was still Proposed. It stays Proposed until Stas's `/lgtm`.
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
- Under option B one miss was left, and the design said so until 2026-12-13: a Narrator that sends the term and then does not call the surrender while the condition holds. The fight ends as a win and the player loses the choice behind the yield. The outside review Stas brought on 2026-12-12 19:19Z named it, and his decision of 2026-12-13 closes it.

## Options

### A. The Narrator's term only, as 0115 has it
- Pro: nothing to build, and one home for every term of a fight.
- Pro: the Narrator can fit the surrender to a fight nobody wrote.
- Con: a deed the header promises is reachable only if the Narrator remembers one argument. The miss is silent, and the player pays for it in the next scene with a choice that is never offered.
- Con: the condition can differ between two runs of one scene (0115's own con), which a scene whose later decision stands on it cannot afford.

### B. The header may carry it, and the Narrator calls the surrender (chosen on 2026-12-12, replaced on 2026-12-13)
Where a header's `on_end` has a `surrender` rule, the header may also carry the surrender condition, in the scene file's own type. The table sends it with `start_fight`, as it sends `on_end`, and the header's replaces any the Narrator sent. The Narrator still calls the surrender while the condition holds. A header without it plays as A.
- Pro: a surrender deed a later scene reads no longer depends on the Narrator remembering the term, and the condition is the same in every run.
- Pro: no change on the wire is expected. The field is there; only who fills it changes.
- Pro: the Mill yard, and every scene written under 0115, loads and plays unchanged.
- Con: one term now has two homes. An author has to know which one a scene uses, and a header that leaves the condition out still has A's silent miss.
- Con: a condition in data cannot bend to a fight the Narrator stood differently, and the header is written before the Narrator has given the nameless foes their handles (open at build, below).
- Con: the deed still depends on the Narrator's memory, one step later: it has to call the surrender. A miss there is as silent as A's.

### C. The header must carry it
A header whose `on_end` has a `surrender` rule and no condition is a load refusal.
- Pro: no surrender deed anywhere depends on the Narrator remembering the term, and a load check holds that.
- Con: every text header with a surrender rule must gain the condition in the same PR. On main that is one file, the proof copy `s3_mill_yard.md`, and the tests that read it; the Mill's own replay starts from `s3_mill_yard.json`, where the server already refuses a surrender rule with no condition (`encounter_terms_problem`). The cost is small.
- Con: it rewrites 0115 for every pack, on the evidence of one pack that is not written yet: the surrender stops being a term the Narrator may fit to the scene.
- Con: it does not close the miss of a surrender that is never called.

### D. The header may carry it, and the engine takes the surrender (chosen; Stas, 2026-12-13 19:42Z)
As B for where the condition lives and who sends it. Then: when a condition that came from a header holds at a turn's end, the engine ends the fight as a surrender on its own. The Narrator does not call it; the Narrator tells it. The header's surrender rule carries `yielded`, the people who must be among those who gave up for the surrender deed to be written (fight 2 of the Godmother: `[nell_hale]`). A header without the condition plays as A, the Narrator's call included.
- Pro: a surrender deed a later scene reads depends on nothing the Narrator remembers: neither the term nor the call. The decision behind the yield is always offered when the fiction earned it.
- Pro: the same fight ends the same way in every run, so a test with no model can hold it.
- Pro: with `yielded`, a surrender where the named person is dead does not write that person's deed.
- Pro: the Mill yard, and every scene written under 0115, loads and plays unchanged.
- Con: the Narrator can no longer hold a surrender back for a beat, or let a fight run a turn longer because the table wants it. In such a scene the moment of the yield is the engine's.
- Con: one small change on the wire, so the server can tell a header's condition from the Narrator's (Rule 1).
- Con: as B, one term has two homes, and a condition in data cannot bend to a fight the Narrator stood differently.

## Decision

D, decided by Stas on 2026-12-13 19:42Z. It keeps B's home for the condition and takes the last step out of the Narrator's memory: at this table the record remembers and the model tells. A and B both leave a vote of the Godmother on something the Narrator has to remember. C is cheap on main, but it turns a term 0115 gave the Narrator into a load refusal for every pack, and still leaves the call.

What stays the Narrator's: telling the surrender, surprise (but for the one term a read may set, design §4.2 rule 4), early ends, who stands where, and, in a scene whose header carries no condition, the surrender term and its call exactly as 0115 has them.

## Consequences

- The rules, as a test could check them. (1) For a scene whose header carries the condition, the `start_fight` the table sends carries the header's condition whether or not the Narrator sent one. (2) When that condition holds at a turn's end, the engine ends the fight as a surrender with no command from the Narrator. (3) The header's surrender deed is written only if every person in the rule's `yielded` is alive among those who gave up; otherwise the fight still ends there and the header's `won` deed is written. (4) For a scene whose header carries no condition, the fight carries the Narrator's term or none, and the Narrator calls the surrender, as on main.
- Contract: one additive change is expected, under Rule 1, by the implementing thread: an optional flag on `start_fight` that says the condition came from the header (working name `taken`; design §8). Without the flag the engine behaves as on main. Open item 5 of this record's first draft found that the scene file's surrender rule has a `yielded` list and that main's text header sends it empty; the header gains the key. I did not re-read the server's handling of either in this pass.
- Visibility (Rule 3): the condition and `yielded` are scenario data, DM only, as today. The surrender itself is public, as today. No player view changes.
- Rule 4 is untouched: no roll is set or ruled by anyone. The engine evaluates the condition after every turn, as it already does, and now acts on it.
- The table hands the Narrator the fact that the fight ended in a surrender and who gave up, to tell. An untold surrender changes no record; it is a highlight for Dina's check, never a gate.
- The text-scenes design's sentences "the Narrator reads them from the text and sends them once" (§3.4) and "the Narrator's tool carries the first three" (§4 item 2) are refined for such a scene, for the surrender term only. That design is not edited here.
- The scene's text keeps its sentence on how the fight can end, so the Narrator can tell it when it comes.
- Used by both fights of the Godmother (design §7.4). Built in T2 (design §13); its table half waits on CON-55.
- Exit rows, Yan's to number. Design §15 row N14, lowest layer a test with no model: a text scene whose header carries the condition is played by a scripted Narrator that sends no surrender term and no call; the surrender is taken when the trigger holds and the header's surrender deed is written; the Mill yard, with no condition in its header, plays as on main. Row N20, the same layer: with the person in `yielded` dead, the fight ends, the surrender deed is not written and the `won` deed is.
- No longer a risk of the pack: a Narrator that does not call the surrender while it holds.

Open at build (T2). None reopens the decision; each is a rule the implementing thread settles in its PR.

1. How the header names the creatures that give up. Nameless foes get their handles when the Narrator places them, after the header is written. The design's fight 2 says "every hostile listed". My reading, not a decision: the header carries the triggers, a leader is a person of `here` named by id, and the table fills the creatures from the fight's hostile participants.
2. Which fight of the scene gets the condition. `on_end` goes with every fight and is read only at the win that clears the scene; a condition's creatures must be participants, so it cannot go with every fight. Proposed: with the `start_fight` whose participants include every person the condition names, as `held` goes with its holder (design §6 rule 2).
3. Whether the Narrator's tool still shows its `surrender` argument in a scene whose header carries the condition. Either way the header's is the one sent, and the engine takes it.
4. The header key's name, the flag's name, and whether a condition in a header whose `on_end` has no `surrender` rule is a load refusal.
5. Settled on 2026-12-13: the header carries `yielded`. Left for T2: what "alive among those who gave up" means for a person who is down and not dead.
6. What the engine does when a header's condition holds in the same turn in which the last hostile falls: a surrender or a win. Proposed: a win, as on main, since nobody is left to give up.

## Revisit when

- A trace finds a fight whose header had a `surrender` rule and no condition, where the Narrator sent none and the deed could not be written: then C, with the condition added to the proof copy of the Mill yard in the same PR.
- A trace or Vera's read finds a surrender the engine took at a moment the table could not believe (a foe who yields in the middle of a blow that was winning): then the taking gets a beat, such as the end of the round, before B is considered again.
- A pack's surrender cannot be said in the type's three triggers: that fight stays the Narrator's term and its text says so; a second such fight reopens the type.
- 0115's own "Revisit when" sends a fight's terms back to a generator (its option A): this record goes with it.

## Sources

- `docs/design/the-godmother-system-design.md` §0 item 5, §3 question 16, §7.4, §8, §10, §13 (T2), §15 rows N14 and N20, §17.2, §17.8 item 9.
- `docs/design/the-godmother-prototype.md` (scene 3: Hesta kneels; scene 5: the Godmother's fall ends the fight).
- `docs/design/text-scenes-design.md` §3.4, §3.5, §4 item 2; decision 0115.
- `crates/nat20-api-contract/src/envelope.rs` (`StartFight.surrender`, `on_end`), `scene.rs` (`SurrenderCondition`, `SurrenderTrigger`, `EndWhen`); `crates/nat20-table/src/agents/dm.rs` (the `start_fight` tool); `scenarios/the_silent_mill/scenes/s3_mill_yard.md`.
- Stas's decisions of 2026-12-12, 17:53Z, and of 2026-12-13, 19:42Z, in the pack's thread (table #721).
