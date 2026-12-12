# 0135. A lost fight writes its loss deed and closes the pack in that world

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Stas, 2026-12-12 17:53Z, in the pack's thread (table #721): «след и закрыт» ("a trace, and closed"). A lost fight writes a loss deed and the pack is closed in that world; the children are lost, Wendford meets the next contract with it, and the pack is not reopened for a second company. Lev Neiman wrote this record afterwards, at the third review round's ask (`docs/design/the-godmother-system-design.md` §17.8 item 9). The record stays Proposed until Stas's `/lgtm` on table #721.
- **Touches:** [0115](0115-a-scene-is-text-the-narrator-stands-it.md), beside whose `on_end` the new key sits; [0097](0097-held-creatures-lost-by-the-round.md), whose outcome deed is not written at a loss; [0130](0130-a-certain-reader-at-an-arrival.md), whose `certain` reader tells the cause.

## Context

The ground is the bible's Consequence 4 (`.claude/skills/zoya/references/commandments.md`): "A total party loss ends the quest, never the world: the engine writes a loss deed on the fight's lost end, and the next quest there reads it as a cause (Stas, 2026-12-06)."

- The November draft of the Godmother left a loss rule out. Zoya's board of 2026-12-12 marked it against Consequence 4: the row cannot be struck without an amendment to the bible, and she proposed none (design §17.2).
- The open task `tasks/backlog/API-67.md` (2026-12-06, todo) describes the same loss deed as a rule inside `on_end` (`when: lost`), with the Mill's `mill_lost` as first user. That is the in-list shape this record argues against two bullets down; the task now points here, and its "Done means" is rewritten when this record is accepted or dropped.
- A fight that carries `on_end` takes no flight (API-65), so in this pack the party wins a fight or falls in it. The oak chamber has no way on but through fight 2.
- On main `on_end` is a list of `Surrender` and `Won` rules, and a fall writes nothing. As the design reads `EndWhen` (`crates/nat20-api-contract/src/scene.rs`; design §6 rule 11), once the world holds any deed that list names, the fight writes nothing more. A loss deed put inside the list would spend the list for every later company without anyone having chosen that (the second review's finding 3).
- The world keeps first outcomes: a pack loaded again on a world that holds its deeds rereads none of them (design §12).
- By the time a company falls under the oak, its night has written the deeds of scenes 1 to 4 into that world: who was named, which way in, the promise. A second company loading the pack would be read against a first company's choices.

## Options

### A. No trace, and the quest restarts
A fall writes nothing. The next company finds the pack as if nobody had come.
- Pro: nothing to build, and no company is ever shut out of a quest.
- Con: against Consequence 4.
- Con: the fall is the largest thing a company can do in the pack and nothing reads it. The children hang in the web again for whoever comes next.

### B. A loss deed, and the pack reopens with what was lost
The next company enters a lair that remembers the first: the sleepers who died are gone, the hill knows a company came.
- Pro: the deepest way back. A second company walks into the first one's failure.
- Pro: no quest is ever shut in a world.
- Con: every rule of the pack needs a second form for a load that follows a loss: `held` reordered for a sleeper already dead, first outcomes reread, the first company's deeds of scenes 1 to 4 told apart from the second's, and a second set of lines for every scene. None of it is in the scope, and none can be tested until the first form exists.
- Con: the loss has no lasting price. The children can still be saved by whoever tries next.

### C. A loss deed, and the pack closed in that world (chosen)
The fall writes one deed. The pack does not load in that world again, and Wendford tells the next company why.
- Pro: one deed, one refusal, one scene at Wendford. Nothing is built for a load that never happens.
- Pro: it is Consequence 4 as written: the quest ends, the world goes on, and the next arrival reads the loss as a cause.
- Pro: the fall costs something that stays lost, and the stake is told in the fight before it is paid.
- Con: every later company in that world is shut out of the pack, by people it never met.
- Con: a company that falls on Bald Hill closes a lair it never saw.
- Con: the path with every sleeper alive (0097's guarantee) is paid for by fighting one hand short, and a lost fight now costs the pack (design §14).

## Decision

C. A is against the bible and leaves the fall unread. B is the richer return, and every rule it needs serves a second load whose first form is not built. Stas's word is that the children are lost, and a pack that reopens would un-lose them.

## Consequences

As the design has them (§6 rule 11, §8, §9, §10):

1. **`on_loss`.** A header that carries `on_end` may carry `on_loss`, one deed, in a key of its own beside `on_end` and outside its rule list. The table sends it with `start_fight`. When no party participant stands, the count of 0097 stops, the engine writes that deed with `by` the participants, and the count's outcome deeds are not written. With `on_loss` in the header, a won fight writes exactly what main writes today.
2. **The pack ends there.** No later scene is played.
3. **`closed_by`.** The pack's `adventure.json` names its loss deeds in `closed_by`. The engine refuses to open a session of that adventure on a world whose deed book holds one of them, with the reason `pack_closed`. A pack with no `closed_by` opens as on main.
4. **The cause at Wendford.** Each loss deed has one `certain` Wendford scene (0130), which the next company in that world meets at its arrival. The deed's `by` is the company that fell, so the scene can name them. Its text is Zoya's.
5. **Load rules** (design §4.2 rule 9): `on_loss` is one of a header's writers, and a deed named in `closed_by` counts as named.
6. **Contract, additive (Rule 1):** `start_fight.on_loss {deed}`; `new_session.closed_by: [deed]`; the error reason `pack_closed`. All of it is scenario data in the DM's view; no player view carries a deed (Rule 3).
7. **In the Godmother:** `fell_on_bald_hill` and `fell_under_the_oak` (working ids), one in each fight's header, both in `closed_by`, one Wendford scene each. Engine and table work is T2; the pack's `closed_by` and the two scenes are T8 (design §13).
8. **Not built:** a pack opened again in a world where a company fell, and every rule that would serve it.
9. **Exit row N8** (design §15), lowest layer a test with no model: a fight with no party participant standing writes its `on_loss` deed and no sleeper outcome; a new session of the pack on that world is refused with `pack_closed`; the next Wendford arrival there loads that deed's `certain` reader; and with `on_loss` in the header a won fight writes what main writes today.
10. **What it costs the player:** a quest gone from a world for good, sometimes by a company the player never met. The seeded table of design §14 reports how often the policy that cuts the children loose first loses fight 2, and Stas reads that number.

Open at build. None reopens the decision; each is a rule the named PR settles.

1. **The third company** (design §17.8 item 5; 0130, T9). A `certain` scene is `once`, so by the review's reading the second company at Wendford hears why the oak is closed and the third does not: it finds no pack and no cause. Say what a loss reader does after its first telling. I did not re-read `once` on main for this record.
2. **Nell dead, and then the fall** (the same item). A company can kill Nell and fall in the same fight, so `killed_nell_hale` and `fell_under_the_oak` can be held together, a pair the design's §5.2 says does not meet. 0130's rule 3 orders two eligible readers; whether both are told is T9's.
3. **A line for the closed pack** (design §17.8 item 8, §11; T5, T8). The mechanism is a refusal. If the table can only refuse a company that goes to the oak, that refusal is a player-facing line, and it goes to Vera alone before it ships.
4. **What saves the world after the fall** (design §17.8 item 8; T2, T8). The deed closes nothing unless the world that holds it is the one the next company loads. If a fallen session's world is not saved, an older save reopens the pack. Row N8's second clause tests only the refusal on a world that already holds the deed; that the fallen session's saved world holds it is proposed row N15 (design §15). API-67 notes that today the table only ends the adventure when the party is down.
5. **Vera** (CLAUDE.md's litmus). Not asked yet, so there is no answer to quote. "Losing progress" is on her quit list and a quest closed for good is the nearest thing this pack has to it. The Wendford scene that tells the cause and the refusal line of item 3 go to her together, alone, before T8 ships; if she stops there, that is a signal for "Revisit when".

Open with Stas and Zoya, and not settled here:

- The children still in the web when the company falls, and nobody marked dead after a fall on Bald Hill (design §16 item 2, §17.8 item 10).
- What Wendford says of a company that fell, and whether Nell sits at the well in such a world (design §3 question 9, §12): Zoya's.

## Revisit when

- The seeded table of design §14, or an exit run, shows the company that cuts the children loose first falling often enough that the guarantee is paid for in closed worlds. The number that counts as often is Stas's.
- A world is played by the companies of more than one human: then one table's fall shuts a quest for strangers, and B is priced.
- A second pack takes `closed_by`, or a world holds so few packs that one fall leaves its next company nowhere to go.
- A trace shows a company arriving in a world where one fell and no line about the oak reaching it: then the loss reader's `once` changes in 0130.

## Sources

- `.claude/skills/zoya/references/commandments.md`, Consequence 4.
- `docs/design/the-godmother-system-design.md` §2, §3 questions 9 and 11, §4.2 rule 9, §5.2, §6 rule 11, §8, §9, §10, §11, §12, §14, §15 (row N8), §16 item 2, §17.1, §17.2, §17.8 items 5, 8, 9 and 10.
- Decisions 0097, 0115, 0130; `crates/nat20-api-contract/src/scene.rs` (`EndWhen`); `tasks/cards-become-scenes/API-65.md`; `tasks/backlog/API-67.md`.
- Stas's decisions of 2026-12-12, 17:53Z, in the pack's thread (table #721).
