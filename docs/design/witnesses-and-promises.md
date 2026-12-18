# What did they hear, and what did they do about it?

Proposal for a session experiment. No schema, public tool, persistence or deployment change is approved here.

**Acceptance.** If two people play Bren very differently and come out of The Silent Mill with practically the same story to tell, we have made too little use of AI.

## The mistake to catch

In the reported village run a character claimed to be the Hollow King's herald. The dialogue export omitted the engine entries. A reader attributed Osric's disbelief to the Narrator. The player later confirmed a failed Deception check. These are three different pieces of evidence. The speech happened. It did not persuade Osric. Whether the King sent anybody is still unknown to the table. The recording ends too soon to judge a return.

In a second run a captive asked to talk inside. He was brought inside and the question vanished. Later a player agreed to wait while others went upstairs. Waiting gave them time. It said nothing about that player's views on letting the captive go.

## Try it first with the memory we have

Today the Narrator calls `remember` with prose. See `crates/nat20-table/src/state.rs` for the guarded write to `dm_memory` and the private `memory:dm` entry, and `crates/nat20-table/src/agents/dm.rs` for the seat's copy and prompt on reopening. Use one short sentence per consequential change. Keep mechanical outcomes in the engine. In review, align the private entries with the original turn and engine response before diagnosing a miss. Mark missing evidence unknown.

> Bren claimed the King's authority to Osric and Bertil on the green. Osric doubted him. Bertil's view is unknown.
>
> Snitt offered to answer Bren's question indoors. When they cross the sill, Snitt owes the next word.
>
> Torva said she would untie Snitt. Bren chose to wait. The rope was still on when Torva left.

Those are possible private notes. Each requires support in its own run. Drop an absent witness. On fulfilment record what changed. Keep only consequential changes, including a commitment made without a roll. An engine deed can corroborate a promise without describing its terms.

## If prose loses the distinction

Compare the same exchanges with a private index derived from the accepted entries. Build it in replay first. Free prose is cheap and preserves nuance. An index makes open commitments searchable but adds attribution errors, token cost and another copy to protect. Adopt neither new storage nor a new tool until paired runs show where prose fails.

| Kind | Whose evidence | What can change |
| --- | --- | --- |
| Event | An observed act or a reference to its engine result | Later events can undo its effects. Keep the original. |
| Claim | Speaker and actual audience | Independent evidence can support or contradict it. |
| Belief | One listener, grounded in a reaction or ruling | Revise only that listener's view on new evidence. |
| Promise | Speaker, beneficiary, terms, condition and witnesses | Open, fulfilled, broken or released. A failed check alone changes none of these. |
| Intention | Actor and declared next act | Pending, abandoned, blocked or performed. Only an event establishes performance. |

Each item needs its session, scene, source turn, source entry, participants, known witnesses and, if relevant, a trigger and the earlier item it updates. Preserve conditions verbatim where a paraphrase would change them. Unknown audience gives nobody new knowledge. A report adds a new speaker and recipient. It never retroactively puts a listener at the original scene.

At an entrance, bring forward due commitments. At an encounter, bring forward the present witnesses' relevant knowledge. Let the interested person act or show what blocked them. A repeated name can prompt a question. It cannot grant a secret, change a failed check or force a joke. An unrelated remark can expire with the session. Never infer the human's feelings.

Rebuild from the private session record in order, deduplicating by source entry and item. On reset discard the index. On a missing source, skip the inference. Only the Narrator sees private notes. Keep hidden values out of notes and player views. Use references for adjudication. Apply existing visibility checks to any rendered response. No raw logs in public review material.

## How to reject it

| Lowest useful test | Probe | Failure |
| --- | --- | --- |
| No model | Replay a failed check with the speech, then omit the engine entry. Rebuild twice and reset. | The lie becomes true, a missing result becomes a ruling, duplicate obligations appear or another session inherits a note. |
| No model | Compare Narrator and player projections, including another player's private conversation. | A private note, hidden value or unheard claim reaches a player. |
| No model | Check both outcomes of threats, persuasion and an explicit release bargain in both rooms. | Either outcome invents or erases a promise. |
| Small live scene | Press in the yard, accept a delay, then try a run without a prisoner. | A room change forces a repeat, hands out an answer for free or conjures a captive. |
| Small live scene | Try waiting, barring the stair and leaving after hearing the plan. | The table asks for permission to play Torva, treats waiting as endorsement or skips a possible intervention. |
| Full run | Return to the same witness and, separately, to someone who never heard the claim. | Both react as witnesses, or the response quietly reverses the check. |
| Person | Run the paired retelling below. | The stories are interchangeable. |

### Paired retelling

Keep the opening, party, character, build and model settings fixed. Record seeds where available. Let two people play independently. Give neither a script. Before showing them logs or the other run, ask each what happened that they would tell a friend. Keep the answer in their words.

Give a blind reader both accounts and two shuffled sets of later responses stripped of the humans' lines, identifying labels and stylistic cues. Ask them to match each account and explain why. For each match trace an initiative, a witness or changed circumstance, and a later action, refusal, offer or question. Swap the responses. If both still fit, fail. Different prose, luck or the same gag repeated cannot carry the result. If the approaches barely differed or a run ended early, mark inconclusive and repeat. Record each verdict with the two supporting moments, not a score for eloquence.

A calibration pair, invented for review, with the same rescue and pay in both runs:

- “I tried to collect tribute. The reeve thought I was a fraud. When Wenna named the King he wanted me to explain how I'd known before she came home.”
- “I told the miller I'd ask the reeve about his loan in private. On the green he waited until the purse came out, then took me aside before I could open my mouth.”

These illustrate the test. Only actual players can pass it. For a miss, locate the first lost link in source, note, recall, response or retelling. Add a deterministic regression wherever the missing link is observable without a model.
