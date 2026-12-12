# The Godmother (the lair under the Barrow Oak): system design

Status: Proposed. Lev Neiman. First drawn 2026-11-24 (table #492, merged 2026-12-03); redrawn 2026-12-12 on main 5cecc6a at Stas's word (2026-12-12 08:21Z, "Ok for all recommendation", number 3), and Proposed again until his `/lgtm`. Scope: `docs/scope/the-godmother-scope.md` as redrawn by Yan on the same day (in the same PR); its sixteen questions are answered by number in §3. If Stas rejects the scope's redraw, answers 13 to 16 fall with it. Author's read: this page carries no verdict on itself, and Zoya's board check and Vera's read of §11 were made on this redraw on 2026-12-12 and are quoted in §17 (decision 0069); Lev has not answered them.

Decision drafts: 0097 stands, edited for this redraw. 0095 and 0096 were written for deck cards and are retired without ever being accepted; 0130 (a certain reader at an arrival) and 0131 (a decision in a pack scene) replace them.

Naming (Stas, 2026-11-23): the hill folk call the spider the Godmother («Крёстная»), which is also the pack's name; the pack id is `the_godmother`. Her true name, Arachta («Арахта»), is the Narrator's, and only Nell says it; no mechanism reads it. She is a beast: she never speaks and never yields. The map's `pack_slot` for `barrow_oak` is still `lair_of_arachas` (`worlds/wend/map.json`, checked today); the first content PR renames it with the assertion in `crates/nat20-world/tests/worlds.rs`.

What moved since November, in one list: Restrained is ENG-53's, not this pack's; Recharge (dice), monster spellcasting and forced action come in; a scene is one text file the Narrator stands (decision 0115) and deck cards are gone (0124); the table is Rust and the TypeScript leaves at CON-56; the Mill's end brings level 3 (0119); the quest «Камень A» is off the road, so the farm has four states.

## 1. Summary

A party with a history in Wend walks into six scenes that know it: who stands in the scene, who comes in round 3 and what the Narrator is handed to say depend on deeds the world already holds, and the engine says which held. Under the oak, children hang in the Godmother's web and one dies at the end of each round while she stands; the engine counts them. At dawn the company decides what happens to Nell Hale, the human's word first, and on the next contract Wendford meets the party with that decision before anything else.

The retelling: "We cut two of the children out of the web and could not get to the third. At dawn I said where the reeve's niece goes, and a contract later Wendford had something to say about it."

The question the mechanism puts to the player, every turn of fight 2: this turn, a child or the spider?

One new system: a scene reads a deed (§4). Beside it: one block in a fight (§6), one mark on a drawn scene (§5.2), and three core rules that arrive with the monsters (§7).

Said early, to Stas, two things:

1. The scope counts the dawn decision as a need with no engine work if "Cards become scenes already carries a decision in a pack scene". It does not: `put_decision` (API-64, todo) moves a campaign's drawn entry to pending, and this pack has no campaign. The cheapest moment to fix that is now, while ENG-52 is unwritten (§5.1, decision 0131). The cut, if it is too much: the decision moves to Wendford on the next contract and dawn ends without it.
2. Command takes a turn from the human. That is a real cost and I keep it, with three rules: no menu on a turn that is not theirs, the word said before it lands, and a count in the exit trace (§7.3).

## 2. Records

Eleven rows. Deed ids are working ids; Zoya may rename any until the pack PR opens.

| Record | Who writes | When | Who reads | Where the player sees it |
| --- | --- | --- | --- | --- |
| The older deeds of scope §2 item 2 | already written on main | earlier contracts | a scene's reads (§4), once, at the load | a person who is or is not there; one sentence from the Narrator that names the cause |
| `scene_read`: which reads held, with each deed's `by`, day and contract | the engine | right after the scene loads | the table (who to place, which fight terms to send, which lines to hand over), Dina, the trace | only through the three effects above |
| `hesta_known` or `hesta_unnamed` | the engine, a typed check in scene 1's header | on its success or its failure | scene 3 (who leads the hill), scene 4 (whom the promise is made to) | Hesta or a neighbour leads fight 1 |
| Scene 2's decision: `cut_the_ewe_loose`, `went_round` or `back_way` | the engine, the choice's `remember` (§5.1) | when the decision is voted | scene 3: no surprise after `cut_the_ewe_loose`; scene 5: `went_round` brings a fourth sleeper, `back_way` brings surprise and keeps the round-3 arrival out | fight 1 opens with the hill ready; fight 2 opens unseen, or with one more child in the web |
| Fight 1's end: `bald_hill_yielded` or `bald_hill_to_the_end`; `killed_<person>` | the engine, the header's `on_end` and the death rule | at the party's win; at a death | scene 4: the promise is offered only after a yield; a read tells the empty hill otherwise | there is a captive to promise to, or there is not |
| The promise (one deed a choice), then `nell_doubts` or `signal_fire_lit` | the engine, scene 4's decision and the check under its choice | when voted and rolled | scene 5: `signal_fire_lit` brings two Giant Wolf Spiders in round 3; scene 6: the promise is read against the dawn, and one dawn choice opens only on `nell_doubts` | two more spiders; the captive at the fold gate, faith kept or broken |
| Fight 2's end: `nell_yielded` or `roots_to_the_end`; `killed_nell_hale` | the engine, `on_end` and the death rule | at the party's win; at her death | scene 6: the dawn decision is offered only on `nell_yielded`, and a read tells the dawn without her otherwise; `the_fair_price` (§3 question 9); Wendford (§5.2) | the decision comes, or Osric rides up to it |
| A lost sleeper: the event `held_lost`, and the person dead in the world's people | the engine's count (§6) | at the end of a round | scene 6: a dead person of `here` is not placed (0115's own guard); the people list on the next contract | the line of §11 in the fight, as it happens; who is missing at the fold gate |
| `all_sleepers_woke` or `a_sleeper_did_not_wake` | the engine's count | at fight 2's end, the party winning | scene 6: one read each | the dawn |
| The dawn decision: `nell_sent_to_the_reeve`, `let_nell_go` or `nell_given_to_the_shrine` | the engine, the choice's `remember` | when voted | three drawn scenes at Wendford, each marked `certain` (§5.2) | the first thing Wendford puts to the party on the next contract |
| A forced turn (`turn_forced`), in the fight's log only | the engine | when a commanded creature's turn starts | the seat; the exit trace's count of turns the human lost | §11 lines 4 to 6 |

Cut since November: a deed for each lost sleeper (the dead mark on the person does that job with data the engine already holds); Snitt as a person on the slope (Zoya: it decides his fate, which the scope leaves out); the read of `wenna_saved` as a pay-off (every Mill win writes it, so it is a gate and no more); the fifth farm state.

Not kept: who saw a deed; the round a sleeper died in; a marker for the Godmother's death; anything about the Hollow King. `party_ambushes` stays a session flag set by a rolled check, which is what 0115 lets the Narrator name surprise on.

## 3. The scope's questions, by number

1. **What a reading scene adds to the wire.** The reads live in the text scene's header, the line for each in the scene's text (§4.1). The table sends the header's reads with the scene's load; the engine evaluates them against its own deed book and logs `scene_read`, DM only. The engine must be the one: in a site session the table has no view of the deed book. Additive: one optional field on `load_scene`, one event kind (§8).
2. **The promise in scene 4.** A decision the seats vote on (§5.1), with a typed check under each choice: the vote picks the promise and writes its deed; the roll writes `nell_doubts` or `signal_fire_lit`. A check alone would leave "which promise" to the Narrator's reading of the table.
3. **Sleepers.** People of the scene's `here`, placed by the Narrator like anyone, neutral, in no initiative. From Initiative each is Restrained in a web of the Godmother's (§6). Cut loose: one attack against that web, the act that frees a webbed friend in fight 1. Lost: one at the end of each round from a round the header names, while she is conscious; a lost sleeper is dead. A player view shows a sleeper as a named creature with a position, a health band and the Restrained condition; never the round, the order or who is next.
4. **Fight 2.** The round-3 arrival is a read (`if: signal_fire_lit`, `unless: back_way`) that carries an arrival; the table sends it with the fight and the engine places it (§4, §8). `standing_at_most` cannot watch one creature and yield another; `leader_down {godmother}` can, and she is down when it holds, so she never yields. An arrival's creatures join the fight's surrender list, so a surrender leaves no hostile spider behind (the November draft left two).
5. **The Web, Recharge, spellcasting, forced action.** Stat blocks are registry JSON. Recharge (dice) is code: a new recharge rule beside those core has (four variants, five registry strings; §7.1), rolled at the start of the creature's turn by core, surfaced by the adapter as a roll with an id (`rN`), DM view only. The web is a thing that can be attacked and holds ENG-53's Restrained until it is destroyed; probably code. Monster spellcasting is mostly JSON: a per-spell resource on core's existing `daily` recharge. Forced action is code. What a player sees when Command takes a turn: §7.3.
6. **The Bald Hill farm.** Four states, three reads. Both brothers alive: the scene's base text, no read. Col dead, or Dunn dead: one person read each, the survivor standing in one Cultist's place under his own record, so his death is recorded. Both dead: one line read. Two states are prose only.
7. **Level 3 pregens.** Not built: I design Yan's recommended branch (b). The other branch's cost is in §16 item 5.
8. **Which records outlive the contract.** Every deed does, mechanically. Meant for later readers: the dawn decision, fight 2's end, `killed_nell_hale`, the two sleeper outcomes, each dead sleeper in the people. Read only inside the pack: the rest of §2.
9. **Nell after the pack.** Zoya's answer, on this design's carrier: `the_fair_price` keeps coming, Nell leaves its `cast` (so her death never removes the scene), and she stands in it by a person read with only an `unless` (`nell_yielded`, `roots_to_the_end`, `killed_nell_hale`); one line read per outcome says who sits at the well now. The text is Zoya's. Her record's `monster` and `attitude` do not change: the attitude step is out of scope.
10. **The roster for the exit pair.** A saved party that reads on the exit build and holds a Mill deed and a road deed, both halves from copies of it; under branch (b) the engine's own level-up brings it to level 3. It waits on `--roster` (table #715, open; not on main today). Fallback: a committed roster written by a scripted run with no model on the exit build. A deed's `by` keeps its meaning, because no pregen replaces anyone.
11. **Fight 2 without a win.** The count writes its outcome only at a party win. A fight that carries `on_end` takes no flight (API-65), so the party wins or falls. A fall writes nothing and scene 6 is not played: §16 item 9. The chamber has no way on but through the fight; that is a content rule Zoya's read holds.
12. **Arrival without a draw.** Decision 0130 and §5.2: an eligible drawn scene marked `certain` loads at an arrival with no roll and no pick. The Narrator's draw by zone and moment is untouched for everything else. 0095's file order is withdrawn: there are no deck files to order. Real competitors exist only at Saltmouth; the rule does not depend on that count.
13. **The layer for exit rows 4b and 4c.** A named gap: nothing on the Rust table plays one scene. Proposed: `nat20-dev play <adventure> --scene <id>` with `--roster` (§13 PR T6), a live Narrator and seats on one scene, on a saved party whose world holds the deeds the scene reads.
14. **The old `pack:check` rows.** Load refusals, in the Rust table's pack load (`crates/nat20-table/src/pack/`): every rule of §4.2 rule 9 and §5 that one pack and its world can show. A `cargo test` loads the pack and asserts no refusal and that slot and adventure id are equal (exit rows 1 and 8). Creature counts and XP budgets are prose in a text scene and no test can read them: the scripted fixtures of exit row 2 hold them.
15. **Decisions 0095, 0096, 0097.** 0095: retired, replaced by 0130. 0096: retired, replaced by 0131 (the promise and the dawn are decisions in pack scenes). 0097: stands, edited (the block travels with `start_fight`; a lost sleeper is dead).
16. **Fight terms and the count.** Data the engine holds. The header's `held` block and a read's arrival go from the header through the table with `start_fight`, never from the Narrator's words, exactly as `on_end` does today. Surprise and the surrender condition stay the Narrator's terms (0115), with one exception a read may make (§4.2 rule 4) and one challenge (§16 item 10).

## 4. A scene reads a deed (the one new system)

### 4.1 What it is

A text scene's header names its reads. Each read is an id, the deeds it needs and the deeds that cancel it, and at most one thing it selects. The scene's text holds one line a read, for the Narrator.

```markdown
---
place: oak_chamber
here: [godmother, nell_hale]
reads:
  - id: fire_seen
    if: [signal_fire_lit]
    unless: [back_way]
    arrives: { round: 3, monster: giant_wolf_spider, count: 2 }
  - id: came_unseen
    if: [back_way]
    surprise: hostile
  - id: cairn_robbed
    if: [robbed_cairn]
---
**If `cairn_robbed`.** (one sentence that names who did what, and when)
```

The shape is shown; every real line is Zoya's.

### 4.2 Rules (each a test could check)

1. A read holds when every deed in `if` is in the world's deed book and none in `unless` is. Both are lists.
2. Reads are evaluated once, by the engine, when the scene loads, and do not change while it is loaded. A deed written inside a scene is read by a later scene.
3. A read selects at most one of: people of `here` (`here: [person]`), an arrival (`arrives`), the fight's surprise term (`surprise: hostile | none`). A read that selects nothing is a line read.
4. What a held read selects is the table's to do, not the Narrator's to remember: a person is in the guard's list (0115 §3.3 step 4) only when the read holds, and the engine refuses to place one whose read does not; an arrival and a surprise term go with `start_fight` from the header, and a read's surprise term replaces the Narrator's.
5. With no world, or a world with none of the deeds, a read with a non-empty `if` never holds and a read with only `unless` holds. The base scene plays (exit row 3).
6. Right after `scene_loaded` the engine logs `scene_read`, DM only: the ids that hold and the deeds they read.
7. The table hands the Narrator the line of every read that holds, in header order. A read that selects something is always told. Of the line reads, the first two are told; the rest are handed over marked "held, not told". Zoya orders the header so the two a player must feel come first. A read held and not told is not a paid row on her board.
8. A deed counts as read only where a read or a draw names it in `if`. A deed named only in `unless` is a gate.
9. Load refusals: a read with no line in the text, or a line with no read; a selected person who is not a registry record; a deed a read names that nothing on the map writes; a deed the pack writes (a header check, `on_end`, `held`, a choice) that no read, draw or choice on the map names in `if`.
10. A scene reads deeds only. Flags keep their one job.

Any text scene may carry reads, a drawn scene included: that is how `the_fair_price` changes (§3 question 9).

### 4.3 What the Narrator says

The line is a sentence the Narrator can say or turn, written by the pack's author, and it names the cause. The Narrator is never asked to recall a deed: it gets the sentence with the deed's `by` and day beside it. Proposed as an item for Dina's check (decision 0110, a highlight and never a gate): `read_untold`, a read handed over as told that does not appear in the scene's narration.

### 4.4 Not built

Reads of flags; reads re-evaluated inside a scene; a whole scene chosen by a deed; "any of" in a read (mutually exclusive deeds take one read each, and at most one holds); a read that changes a number (a DC, a round, a price).

## 5. A decision in a pack scene, and a certain reader

### 5.1 A decision in a pack scene (decision 0131, replaces 0096)

Rules:

1. A pack scene's header may carry one `decision`, in the drawn scene's own type (cards-become-scenes design §6), with its `problem` in the text. No `draw`.
2. The table sends it with the scene's load. The question is open from the load; `put_decision` puts it, in a campaign or in a site session. The Narrator puts it when an act would settle it; the table puts it first when the party proposes to leave the scene. `load_scene` is refused while it is open or pending.
3. Choices carry `if` and `unless` as today. A decision with no eligible choice is never open: scene 6 with Nell dead offers nothing, because there is nobody to decide about.
4. In a site session its effects may only `remember`, `check` and `pay`; any other is a load refusal.
5. A scene with a `decision` has no `on_end` and no `held` (a load refusal): its question is not settled by a fight.
6. The seats vote as at any decision (0124): the human first (0062), a tie to the human, whom `new_session` names for a site session.
7. A person who dies in a site session is marked dead in the site memory's people, so the next contract's people list and every `cast` see it.

Uses: scene 2 (the ewe, going round, or the back way for coin), scene 4 (the promise; its choices all need `bald_hill_yielded`), scene 6 (the dawn; its choices all need `nell_yielded`).

Engine work: API-64 and ENG-52 are both todo. If ENG-52 is written with the open question held by the session and not by the campaign, this is a few lines of it; written after, it is a PR of its own (§13 T3).

### 5.2 A certain reader at an arrival (decision 0130, replaces 0095)

Rules:

1. A drawn scene's `draw` may carry `certain: true`. At an arrival in its zone, an eligible `certain` entry loads with no roll and no pick, after the `soon` queue and before the draw.
2. A `certain` entry has `when: arrival`, a non-empty `if` and `once: true` (load refusals). So it never returns, and never stands in front of the pile twice.
3. Two eligible at one arrival: the one whose deed is older loads; the other is first at the next arrival there.
4. Everything else at an arrival, and every road and night draw, is the Narrator's draw and pick as cards-become-scenes has it.

Uses: four Wendford scenes, one for each dawn deed and one for `killed_nell_hale` (Zoya's board: owed), which exclude each other.

Why not the `soon` queue, which main already has: it is filled by a choice's `add_card`, so it serves only a reader whose writer is a decision. `killed_nell_hale` is written by the death rule, and a site session holds no deck to add to.

## 6. The held and the count (decision 0097, edited)

Rules:

1. A text scene's header may carry one `held` block: the holder, the held people in order, the round the count starts from, and the two outcome deeds. Holder and held are people of `here`, so their handles are their own ids.
2. The table sends the block with a `start_fight` whose participants include the holder. From Initiative each held creature is Restrained in a web of the holder's, with no save. The held take no turn.
3. At the end of round `from_round` and of each round after it, while the holder is conscious, the first held creature still in its web dies: the engine logs `held_lost`, public, and marks the person dead.
4. A held creature whose web is destroyed is safe from then on.
5. When the holder is not conscious the count stops and does not start again.
6. Cutting loose is the stat block's own rule: damage to the web. It is an attack and costs what an attack costs.
7. At the party's win the engine writes one outcome deed: `not_all` if any held creature is dead, else `all_free`. `by` is the party's participants. A fight the party loses writes none.
8. The DM's view of the fight shows who is next and at which round's end. The scene's text carries one authored line that tells the table the children are going, said when the fight opens: a cost may land in round 3, but the table hears the stake in round 1.

The scope's constraint holds by construction, whatever surrender terms the Narrator sends: nobody dies at a fight's end, only at a round's, and never before the end of round `from_round`. The proposal is 3; a seeded table sets it (§14).

Changed from November, on Zoya's board and Vera's read: a lost sleeper is dead in the engine's state, not "lost" in a record only. Vera asked whether the child was dead and whether she could still save him; the answer has to be the engine's, or the Narrator and Dina have nothing to hold the dawn to. The death goes through core's own damage path, as a hazard's does; the engine invents no rule on a creature (Rule 5).

## 7. Core, and Command at the seat

### 7.1 Order and what waits

ENG-53 (Restrained) first, merged to `master` and pinned. Then three core PRs, each with its rule and the monster that needs it (§13). Each PR's description quotes the SRD 5.2.1 block and says trait by trait what is built and what is left out, with a test in `core/tests/` per clause (exit row 9). Checked on fork `master` 8e7a26e: none of the four monsters, no Restrained, no Charmed; of the Fanatic's spells only Hold Person; `RechargeRule` has `Turn`, `Rest`, `Daily`, `Never`. The SRD text is in neither repo, so every block detail below is from memory until a core PR quotes it.

### 7.2 Goals for each rule

| Rule | Goals | Left out, with a note |
| --- | --- | --- |
| Recharge (dice) | the Web is spent when used and comes back only on its roll, at the start of the spider's turn; the roll is core's, carries a roll id in the engine log (Rule 4) and is in the DM's view only; the scripted brain uses the Web when it has it | nothing |
| The Web | a save, then ENG-53's Restrained until the web is destroyed; the web has the block's own Armor Class and Hit Points and can be attacked by anyone who can reach it, the held creature included; the engine can lay the same web with no save at a fight's start (§6) | climb speed, Web Walker, senses |
| Monster spellcasting | a monster definition lists its spells with uses a day; a cast spends a use; the brain chooses among what is left; the save's DC is the block's and never in a player view | Spiritual Weapon until Summons, Light and Thaumaturgy until the narrated-spell shell (scope §11.3 question 2) |
| Forced action | a failed save lays one word; on the creature's next turn core plays that word's act and nothing else, then the effect ends; the brain picks only words core has built; no API word in core (Rule 6) | any word core cannot play. Drop needs an item on the ground and a way to pick it up; if core has neither, Drop is left out and said so |

### 7.3 What the player sees when Command takes a turn

The scope's litmus marks phrase 6 ("What, I just drop my sword?") worse for the human. My answer: it is a cost, not a fake choice, as long as these hold, each a test without a model:

1. **The word before the turn.** When the save fails, a public event names the caster, the target and the word. The table says it at once (§11 line 4). The save is the player's own roll, shown as every save is; its DC is not (Rule 3).
2. **No menu on a turn that is not theirs.** On the forced turn the engine plays the act (Rule 4: no client resolves it). `legal_actions` for that actor offers nothing, the human's seat shows no options, and an AI seat's model is not called. The seat shows one line: what the word was, what the body did, and that the next turn is theirs (§11 line 6).
3. **One turn.** The effect ends with that turn. Nothing is left on the character but what the act did: a place, Prone, a blade on the ground.
4. **Counted.** The run report counts turns each seat lost to Command and to Hold Person. The signal for the next pass: the human loses more than two turns in fight 2 in Stas's half. Then Hold Person leaves Nell's list in this pack before Command does, because Paralyzed can take several turns and tells the player nothing new each time.

I do not challenge the Fanatic. A word that walks a character away from the child she was about to cut loose is a turn a player retells; a silent skipped turn is not, and rules 1 and 2 are what separate them. Whether the lines carry it is Vera's read, not mine.

### 7.4 Fights, as text and data

| Fight | In the text (the Narrator's terms, 0115) | In the header (the engine's) |
| --- | --- | --- |
| 1, Bald Hill, 575 XP, seven creatures | who stands where; surrender when at most two stand; surprise on `party_ambushes` | `on_end`: surrender writes `bald_hill_yielded`, a win writes `bald_hill_to_the_end`; reads for the leader, the surviving brother and `cut_the_ewe_loose` |
| 2, the roots, 1050 XP, eight creatures | who stands where; surrender on `leader_down {godmother}`, every hostile listed | `on_end`: surrender with `yielded: [nell_hale]` writes `nell_yielded`, a win writes `roots_to_the_end`; `held`; reads for the arrival, the surprise and the fourth sleeper |

The Godmother is a registry record of her own, beside the people of scope §2 item 9. That makes her a person of `here`: the guard holds the opening until she stands, and her handle is her id, which `held` and `leader_down` both need.

## 8. Contract

Goals: (a) the DM can always see which reads held and why; (b) no player view gains a deed, a read, a round, an order or a DC; (c) a decision in a pack scene looks to a seat exactly like one on the road; (d) a seat is never offered an act the engine will refuse; (e) every change is additive, and a scene written before it loads unchanged.

| Change | Proposed shape | DM | Owner | Others | Kind |
| --- | --- | --- | --- | --- | --- |
| Scene reads | `load_scene.reads: [{id, if, unless}]`; event `scene_read {scene_id, holds, reads: [DeedDm]}` | yes | no | no | additive; new event kind |
| A read's person | `place_creature` with `npc` is refused for a person whose read does not hold | - | - | - | new error reason |
| Arrivals | `start_fight.arrivals`, in the scene file's `Spawn` type with a round; their creatures join the fight's surrender list | scenario data | none | none | additive |
| Held | `start_fight.held {holder, creatures, from_round, all_free, not_all}`; the DM's fight view gains `held {next, at_round_end, dead}` | yes | none | none | additive |
| A loss | event `held_lost {handle}` | yes | yes | yes | new event kind, public |
| A decision in a pack scene | `load_scene.decision`, in API-64's entry type; `put_decision` in a site session; `new_session.human`; reject reason `decision_open` on `load_scene` | `CardDm` | `CardPlayer`, after it is put | the same | additive, on API-64 |
| A certain reader | `certain: bool` on the drawn-scene entry's `draw` | yes | no | no | additive, on API-64 |
| The web | a target with a handle; players see its name and health band, never its Armor Class or Hit Points | full | band | band | additive |
| A recharge roll | a roll event with its id | yes | no | no | additive |
| A forced turn | a public event when the word is laid and one when it takes the turn, `{actor, by, word}`; `legal_actions` on that turn has no options | yes | yes | yes | new event kinds |

`held_lost` and the forced-turn events carry handles and a word and nothing else: facts of the fiction, like a death. Each change takes the next free version after `1.0.0-dev.82`, in its own PR, in Rule 1 order, with a row in the visibility table. I do not edit the contract; the implementing thread does, and shapes the last three rows after the core PRs show what core gives.

## 9. Carrier for each owed row

From the scope's list and Zoya's board of 2026-11-24 (in git history, §17). I take her carriers except where a line says otherwise.

| Owed | Carrier | Kind |
| --- | --- | --- |
| `snitt_yielded`, `yard_to_the_end` and the six Wendford answers | scene 1, Osric (the three `snitt_yielded` answers); scene 2, an unnamed kinsman (the three `yard_to_the_end` answers). Snitt is not placed | line, one slot each |
| `heard_of_the_low_fires` and the other five `gwyn_news` deeds | scene 2, Gwyn: one slot, the reads exclude each other | line |
| `killed_col`, `killed_dunn` | scene 3: two person reads, one line read | person, line |
| `col_owes_blades` | scene 3 | line |
| `robbed_cairn`, `left_the_cairn_stones` | scene 5 | line |
| Nell's four deeds from `the_fair_price`, and `wendford_turned_cold` | scene 5, where the party faces her: one slot | line |
| The five `salt_on_credit` deeds | scene 6, the boy's mother, all five in one slot | line |
| `wenna_saved` | scene 1, a person read. A gate, not a pay-off | person |
| `went_round` | scene 5: a person read on a fourth sleeper. The carrier is mine; who that child is, is Zoya's and Stas's, and it changes fight 2's numbers (§14) | person |
| `back_way` | scene 5: a surprise read, and the `unless` of the arrival | surprise, arrival |
| `hesta_known`, `hesta_unnamed` | scenes 3 and 4 | person |
| `nell_doubts` | a dawn choice only it opens. No scene 5 line: it would change nothing | choice |
| `roots_to_the_end`, `bald_hill_to_the_end` | scene 6 and scene 4: one line read each (the November draft left both unread) | line |
| The human makes a deed and meets its reader in one pair | scenes 2 and 4, the human's word first; read in scenes 3, 5 and 6 | decision, then person, arrival or surprise |
| The dawn decision; `killed_nell_hale` | four `certain` scenes at Wendford (§5.2) | drawn scene |
| A lost child on the next contract | the dead mark in the people | existing data |
| `saw_the_barrow_lights`, `passed_the_barrow_lights` | no carrier: I would strike them with the lit barrows, which the scope keeps as rumour. Zoya holds them as owed; Stas's call | - |
| Fight 2 lost | no carrier (§16 item 9) | - |
| `killed_gritch`, MAP-13's deed, Snitt's fate, the Hollow King | no carrier here: out by the scope | - |

## 10. Failure

- **No world, or none of the deeds.** §4.2 rule 5: the base scene plays.
- **A read, a line, a person or a deed that does not match.** A load refusal (§4.2 rule 9); the pack does not start.
- **The Narrator does not place a person a held read selects.** The guard refuses the opening, as for any person of `here`.
- **The Narrator does not send fight 2's surrender term.** `held` and `on_end` still work, because they come from the header. Nell cannot yield, the fight ends as a win, `roots_to_the_end` is written and dawn has no decision. The record stays true; the player loses the pack's last choice (§14, §16 item 10).
- **The Narrator gives the Godmother's stat block another handle.** It cannot: she is a person of `here`, placed under her own id.
- **No dawn choice is eligible.** The scene has no question (§5.1 rule 3).
- **The seats do not answer a decision.** The road's fallback applies and the log says so; a deed written by a fallback does not count toward an exit row.
- **The model does not answer on a forced turn.** Nothing waits on it: the engine plays the turn.
- **A sleeper dies to the party's own spell.** It counts as not woken.
- **The party falls in fight 2.** No sleeper deed, no scene 6.
- **Core cannot hold a web as a thing with Hit Points.** Then §6 rule 6 has no carrier and this design comes back before the pack is written; that is why that core PR is first.

## 11. Player-facing lines (for Vera, alone)

The table's own words. No scene text is drafted here. Restrained's own words («в путах», `crates/nat20-table/src/seat_lines.rs`) are ENG-53's and the bestiary's; line 1 replaces them only where a web is the cause. `{Имени}` is the name in the dative, which the party's name forms hold.

1. A character is caught in the web.
   - "{Name} is caught in the web and can't leave the spot. Striking is harder, and being struck is easier. The web can be cut, from inside or by anyone who can reach it."
   - «{Имя} в паутине: с места не сойти, бить труднее, уклоняться тоже. Разрубить её можно изнутри, а можно снаружи, любому, кто дотянется.»
2. The option, one for each web in reach.
   - "Cut the web: {Name}"
   - «Разрубить паутину: {Имя}»
3. A sleeper is lost.
   - "{Name} has stopped moving inside the web. This is death. It is too late to cut."
   - «{Имя} в коконе больше не шевелится. Это смерть. Рубить паутину поздно.»
4. A word is laid.
   - "{Caster} says one word to {Name}: "{Word}". {Name} could not shake it off: on the next turn the body will obey, once."
   - «{Кто} говорит {Имени} одно слово: «{Слово}». Стряхнуть его не вышло: в свой следующий ход {Имя} подчинится, один раз.»
5. A word is shaken off.
   - "{Caster} says one word to {Name}: "{Word}". {Name} shakes it off."
   - «{Кто} говорит {Имени} одно слово: «{Слово}». {Имя} стряхивает его.»
6. The forced turn.
   - "This turn is taken: the word was "{Word}". {Name} {act}. The next turn is {Name}'s own again."
   - «Этот ход отнят: слово было «{Слово}». {Имя} {действие}. Следующий ход снова свой.»
   - The words and acts: "Approach" / «Подойди»: "walks toward the voice" / «идёт на голос». "Drop" / «Брось»: "drops what is in hand" / «роняет всё, что в руках». "Flee" / «Беги»: "runs" / «бежит прочь». "Grovel" / «Ниц»: "falls flat" / «падает ничком». "Halt" / «Стой»: "stands still" / «стоит на месте».
7. The option after a Drop, only if core builds Drop.
   - "Pick up: {item}"
   - «Поднять: {предмет}»

The offer and the warning of November are gone with branch (b) of §16 item 5.

## 12. Out, and not built

As the scope's §3. Chosen not to build, beside §4.4:

- A deed for each lost sleeper; a marker deed for the Godmother's death.
- A change to Nell's `attitude` or `monster` after the pack.
- A second surrender condition in fight 2 for a doubting Nell.
- A deadline the players see as a number. The stake is told, and each loss is a public event.
- A loss rule (`on_end` for a fight the party loses).
- Level 3 pregens, the offer and the warning (branch (b)).
- A replay of the pack on the same world: the world keeps first outcomes.
- A draw, a pile or people views inside a site session.

## 13. PRs

Eighteen at most; fifteen if the pins are one and T3 folds into ENG-52. Rows, sizes and prices are Yan's. No PR touches `game/`. A PR in `crates/nat20-api-contract` or `nat20-api-server` waits on nothing but its row; a PR in `crates/nat20-table` waits on the cutover (CON-55).

| PR | What it lands | Waits on |
| --- | --- | --- |
| D1 | This redraw with 0097, 0130, 0131, the scope's redraw, Zoya's board and Vera's read quoted | Stas's `/lgtm` |
| D2 | Rows (Yan) | D1 |
| C1 | core: Recharge (dice); Giant Spider with its Web on Restrained; Giant Wolf Spider | ENG-53 on `master` |
| C2 | core: monster spellcasting; Cultist; Cultist Fanatic with Hold Person | - |
| C3 | core: forced action; Command; the Fanatic's list gains it | C2 |
| P | table: the pin, once or after each core PR | C1 to C3, full suite green |
| T1 | table: scene reads (§4, §8): contract, fixture, server, the header reader, the lines handed over, the load refusals | D1 |
| T2 | table: `held` and `arrivals` on `start_fight`, `held_lost`, the dead mark (§6) | P (the web), T1 |
| T3 | table: a decision in a pack scene in a site session (0131) | API-64, ENG-52; nothing of its own if ENG-52 takes the goal |
| T4 | table: `certain` at an arrival (0130) | MAP-41, ENG-52 |
| T5 | table: the forced turn at the seat, the web's lines and option (§7.3, §11) | P (Command), CON-55; Vera on §11 |
| T6 | devkit: `nat20-dev play --scene`, with `--roster` | CON-55, table #715 |
| T7 | content: the slot rename, Nell's age (scope item 11) with exit row 11's test, Zoya's lore line | - |
| T8 | content: the pack `the_godmother`, its text scenes and registry records | P, T1 to T3, T5; the registries; MAP-13; the seeded table of §14 |
| T9 | content: the four Wendford scenes; `the_fair_price` with Nell's reads | T4, T8, MAP-42 |
| T10 | Dina's `read_untold`, the report's counts (reads told, turns lost), the exit pair's record | T8, T9, T6 |

Can start now: D1, C2, T1, T7; C1 the day ENG-53 lands.

## 14. Risks

- **Most likely to sink it: the web.** If core cannot hold an attackable web, fight 2 puts no question. Cheapest test: C1's own test of "damage to the web ends Restrained", written first.
- **Cutting a child loose is never worth a turn.** If four level 3 characters bring the Godmother down inside two rounds every time, the count never starts. Cheapest test: 200 seeded fights of fight 2 with no model under two scripted party policies (all on the spider; cut first), with and without surprise, with three and four sleepers, before T8 merges. It sets `from_round`. The signal: either policy saving every sleeper nine times in ten. `crates/nat20-duel` is the house's seeded harness; I have not checked that it can drive a scene's fight.
- **The Narrator does not send or call the surrender,** and dawn has no decision. Cheapest test: T6 on scene 5, several times, before the pair.
- **Counts are the Narrator's reading.** Under 0115 nothing but the scripted fixture holds fight 1 at seven and fight 2 at eight. T6's runs on scenes 3 and 5 count the placements.
- **Command and Hold Person take the human's turns** (§7.3 rule 4 is the measure).
- **Many reads, told thinly.** §4.2 rule 7's cap is the guard; the exit trace counts reads told against reads a seat reacted to.
- **0127** (table #717, open) may move the pack's text to another repo. Nothing here depends on where the files live.

## 15. Exit rows

The scope's eleven rows stand with their layers. Proposed refinements, for the scope's owner to take or leave:

| Row | Proposed | Lowest layer |
| --- | --- | --- |
| 2, added | with the arrival in the fight, a surrender leaves no hostile creature standing | test, no model |
| 4a, made exact | a pack scene's decision writes its deed in a site session, and at the next contract's Wendford arrival the `certain` reader of that deed is the scene that loads | test, no model |
| 4b, 4c | on `nat20-dev play --scene` (T6) | a live run smaller than the exit run |
| 7 | dropped with branch (b) | - |
| 9, made exact | forced action word by word, each built or named as left out | core test |
| 10, made exact | the human's handle is in the deed's `by` by his own word or roll, not as a participant of a fight's end | full run, read by a person |
| 12, new | on a forced turn `legal_actions` has no options, the engine plays the act, and no seat model is called | test, no model |
| 13, new | in each half the stake line of fight 2 is told before the first `held_lost`, or no sleeper is lost | full run, read from the log |
| 14, new | the report states, for each half, reads told against reads held, and turns each seat lost to Command and Hold Person | full run, reported, not a gate |

## 16. Decisions for Stas

1. **A reader that is certain at an arrival** (decision 0130). An eligible drawn scene marked `certain` loads at an arrival with no roll and no pick; everything else is drawn as today. Recommended: yes (option A).
2. **A decision in a pack scene, in a pack with no campaign** (decision 0131). The promise and the dawn are decisions in the pack's own scenes, voted with the human first. Recommended: yes (option A), and tell Yan to put its goal into ENG-52 now, while that row is unwritten. The cut is option C: the decision waits at Wendford.
3. **A sleeper is lost by the round, and a lost sleeper is dead** (decision 0097, edited). One dies at the end of each round from round 3 while the Godmother stands; the engine records the death, and the table says so in the fight. Recommended: yes.
4. **The scope's Out line "an attackable web outside the Giant Spider's stat block".** I read it narrowly: a sleeper's web is her own web, laid at the fight's start, and cutting it is her block's rule. Recommended: accept the narrow reading; without it the sleepers have no carrier.
5. **The level 3 pregens and the offer** (scope §11.3 question 1). Recommended: drop both, as Yan recommends. The other branch costs one table PR, the pregens built by the engine's level-up with a test, two lines rewritten to Vera's read (the story and the purse stay, the price is on the button) and read to her again, and a rule for what a deed's `by` means when a pregen replaces its writer.
6. **Command takes one turn from the human** (§7.3). Recommended: accept, with the four rules there; Hold Person is the first to leave Nell's list if the count says so.
7. **The Fanatic ships without Spiritual Weapon, Light and Thaumaturgy** (scope §11.3 question 2). Recommended: yes; none of the three is something a player would miss in this pack.
8. **The human can be outvoted at dawn.** The decision is the company's: the human speaks first and breaks a tie, and three AI seats can carry it against him. The scope's goal says "the human's own decision" and its item 7 says "the seats'"; they cannot both stand. Recommended: keep the vote and reword the goal; exit row 10 is met by an earlier deed. The alternative is a field for "the human decides", a rule for one decision.
9. **A lost fight 2 writes nothing.** Zoya holds it as owed: losing is a consequence. A loss rule is engine work the scope does not count, and I do not know what a fallen company's next contract is. Recommended: strike it for this pack with that reason, and revisit when a run ends that way.
10. **A challenge to decision 0115, made once.** The record: fight 2's dawn decision exists only if the Narrator sends a surrender term before Initiative, and one forgotten term costs the player the pack's last choice. The refinement: where a header's `on_end` has a surrender rule, the header may also carry the surrender condition, and the table sends it as it sends `on_end`. The cost: three header lines a scene, and one more thing the Narrator cannot fit to the situation. Recommended: yes, for scenes whose surrender writes a deed. Until you decide, 0115 stands and this design follows it.
11. **The Godmother gets a registry record** (§7.4), an eighth person beside the scope's seven. Recommended: yes; its text is Zoya's.
12. **Zoya's carriers** (§9): the kinsman in Snitt's place; a fourth sleeper for `went_round`; surprise for `back_way`; a Wendford scene for a dead Nell; a failure deed beside `hesta_known`; `the_fair_price` kept with Nell out of its cast. Recommended: accept all six, and strike the two barrow-lights deeds. Her items on the name's stress, the lore line and the bible amendment read no mechanism and are hers to bring.
13. **At most two line reads told a scene** (§4.2 rule 7). In November I challenged the scope's list of 24 deeds read; a studio I worked at shipped twelve tracked factions and playtesters noticed two. Zoya took the refinement and it is now a rule here. What is left for you: a read held and not told is not owed. Recommended: yes.
14. **The exit roster** (§3 question 10). Recommended: your own saved Wend party if it reads on the exit build, levelled by the engine; else the scripted fixture.
15. **Rules I follow where the rulebook is silent:** a Proposed record that was never accepted is retired, not superseded; a fallback's deed does not count toward an exit row; a working deed id may be renamed until its pack PR opens; a design redrawn beside an uncommitted scope redraw answers that redraw and says so.

## 17. Zoya and Vera on this redraw

Both read it on 2026-12-12 (decision 0069): Zoya the board of `wend` with this draft, 0097, 0130 and 0131 among her files; Vera the Russian lines of §11 alone, with names in place of the blanks. Lev has not answered either page, so §1 to §16 stand as he wrote them. Their pages of 2026-11-24, and the five review findings against that draft, are in `git log -- docs/design/the-godmother-system-design.md` (table #492).

Would Vera get through this alone? Yes: she was a passenger nowhere and understood every choice, Command included. Three lines need another pass before the content PR (items 16 to 18 below).

### 17.1 What they add to §16, for Stas

16. **§11 line 3, the cocoon.** In November Vera asked whether the child is dead; now the line says "This is death" and she stops believing: the Narrator hands her a verdict nobody at the table could see. The bible wants no withheld fact (Story-space 4). Recommended: the line shows what the company sees, and the death is said plainly at dawn, when the web is cut open; the engine's record is dead either way.
17. **§11 line 2, "Cut the web: {Name}".** Vera cannot tell whose act it is. Recommended: "Cut {Name} out of the web" / «Вырубить из паутины: {Имя}», and the held one's own option reads "Cut yourself out".
18. **§11 lines 1 and 6, Russian.** Take Zoya's wording for both; line 6 also names the caster.
19. **Command on the human is within the bible** (Zoya), on the four conditions in her §3. Vera smiled at «Брось». Her doubt is the shield on a strap, and "pick up: sword" alone: what a dropped hand lets go of is a core question for §7.2.
20. **A lost fight cannot be struck** (against §16 item 9). Consequence 4, in Stas's words of 2026-12-06, has the engine write a loss deed. Recommended: Zoya's smaller fix, a lost branch on both fights (`fell_on_bald_hill`, `fell_under_the_oak`) read by a `certain` Wendford scene. It is one more read and one more scene, not a new rule.
21. **One-slot reads do not exclude each other** (against §4.4): Gwyn's six deeds, the cairn's two, Nell's five and the salt's five can be held together. Recommended: each read lists the earlier ones in its `unless`, and §4.4 is corrected.
22. **Three misses in the carriers:** `the_fair_price` gates Nell on the dawn deeds, not on `nell_yielded`; the promise becomes a person read (the captive at the fold gate), so scene 6 fits the cap of two; `killed_hesta` needs a reader, and the death rule joins §4.2 rule 9's list of writers. Recommended: accept all three.
23. **Two people with no record:** the fourth sleeper (a child with no name) and the neighbour who leads the hill when Hesta is unnamed. Recommended: the child gets a name and a record; the neighbour is an unnamed Cultist and the read places nobody.
24. **The barrow-lights deeds.** §16 item 12 strikes them; Zoya moves the row to whichever quest next goes to the barrows. Recommended: Zoya's; nothing is built here either way.
25. **Is The Way Back on the Chapter 1 road?** Ten of the deeds this pack reads are written only there. If a v1.0 company never plays it, the scene 5 and scene 6 slots never hold. It is a question for the Chapter 1 glue, which has no document yet; it is named here so it is not lost.

What the redraw itself did with the November pages:

- **Vera, the offer:** gone with the offer. **The cocoon:** the line says death and says cutting is too late (§11 line 3). **Who cuts:** anyone who can reach, and the held one (line 1); the option names whom it frees (line 2).
- **Zoya's board:** §9, and §16 items 8, 9 and 12.
- **Review finding 1** (a recurring arrival card starves the pile): dies with 0095; 0130 rule 2 keeps a `certain` entry from recurring.
- **Finding 2** (a `chained` scene card nothing adds): dies with 0096 and the deck.
- **Finding 3** (spawned spiders hostile after a surrender): fixed, §3 question 4 and exit row 2.
- **Finding 4** (`bad_scene` outside a site session): fixed; a pack scene's decision works in a campaign and in a site session (§5.1 rule 2), and exit row 3's no-deed case needs neither.
- **Finding 5** (`roots_to_the_end` with no reader): fixed, with `bald_hill_to_the_end` (§9), and §4.2 rule 9 refuses the next one at load.

### 17.2 Zoya's board, verbatim

> **Zoya, board of `wend` with the Godmother redraw (2026-12-12)**
>
> I could not run `git show` in this session, so I checked November's board against Lev's account of it (§9, §16 item 12) and against the deck files on main.
>
> **1. The board.** Every deed the pack reads has a writer on main: the Mill scenes, `worlds/wend/deck/` and `scenarios/the_way_back/deck/fenn.json`. The pack's own writers come at T8. The table lists only rows that are owed or changed since November.
>
> | Setup (quest, place) | Pay-off | State |
> | --- | --- | --- |
> | Gwyn's six deeds (road, `gwyn_news`/`gwyn_cheese`) | Godmother s2, one slot | Changed. The deeds do not exclude each other: both cards run `once: "contract"`, so two can be held at once. Owed until each read lists the earlier ones in its `unless`. |
> | `robbed_cairn` / `left_the_cairn_stones` (road, `old_cairn`) | s5 | Changed. The card has no `once`, so both can be held. Put `robbed_cairn` first; the other read gets `unless: robbed_cairn`. |
> | Nell's four deeds + `wendford_turned_cold` (Way Back, `the_fair_price`) | s5, one slot | Changed. The card runs once a contract, so the same fix applies. |
> | Five `salt_on_credit` deeds (Way Back) | s6, the boy's mother | Owed in practice. The slot comes third, behind the sleeper outcome and the promise, so the cap means it is never told. Same exclusivity fix. |
> | `saw_`/`passed_the_barrow_lights` (road) | none | Owed. I moved the row off this pack, to whatever quest next goes to the barrows. I do not strike it: the two outcomes write different deeds. Stas decides. |
> | `killed_hesta` (s3, death rule) | none | Owed. Scope §2 item 6 lists it, but §4.2 rule 9 would not catch it, because the death rule is not on its list of writers. |
> | A dead sleeper (s5, `held_lost`) | Next contract: the child is simply absent | Owed. An absence is not a cause anyone hears. Carrier: a line read on `a_sleeper_did_not_wake` in Gwyn's arrival scene. |
> | Fight 1 or fight 2 lost | none | Owed. The bible does not let this be struck (§3 below). |
> | Dawn deeds, `killed_nell_hale` | four `certain` Wendford scenes | Owed. The carrier is set; the text is mine, at T9. |
> | `wenna_saved` | gate | Changed. It is a marker, not a pay-off (Consequence 2). Correct. |
> | `roots_to_the_end`, `bald_hill_to_the_end` | s6, s4, one line each | Paid; new since November. |
>
> Everything else is as in November: the Osric and kinsman slots, `killed_col`/`killed_dunn`, `col_owes_blades`, `cut_the_ewe_loose`, `went_round`, `back_way`, the promise, `nell_doubts`, `signal_fire_lit`, the sleeper outcomes.
>
> A question for Yan: ten of the deeds read are written only on The Way Back's deck. If Chapter 1 does not pass through that quest, the s5 and s6 slots never hold for a v1.0 company.
>
> **2. My six carriers: what was taken, what was missed.**
> - **The kinsman:** taken, as a line read. He has to stay a line. A goblin's kinsman placed in the scene is a person and needs a record, which is Stas's call.
> - **The fourth sleeper:** taken. The child has no name and no record yet. That is a question for Stas, not something I draft.
> - **`back_way` as surprise:** taken as I meant it.
> - **The Wendford scene for a dead Nell:** taken.
> - **`hesta_unnamed`:** taken, with a miss. The neighbour who leads the hill instead is a person read with no registry record, so §4.2 rule 9 refuses the load. Either he gets a record (Stas), or he is an unnamed Cultist and the read places nobody.
> - **`the_fair_price`:** half taken. Nell leaving its cast is right. The miss: her read is gated on `unless: nell_yielded`, which keeps her away from the well even after `let_nell_go`, and Nell back at the well is the hard version of that scene. Gate it on the dawn deeds instead: she stands at the well unless `nell_sent_to_the_reeve`, `nell_given_to_the_shrine`, `roots_to_the_end` or `killed_nell_hale`.
> - **The two-told cap:** taken, but scene 6 overflows it. Make the promise a person read: the captive at the fold gate, faith kept or broken. A read that places a person is always told, so it does not count against the cap.
>
> **3. Against the bible.**
> - §16 item 9 and §12's "a loss rule, not built" go against Consequence 4: *"A total party loss ends the quest, never the world: the engine writes a loss deed on the fight's lost end, and the next quest there reads it as a cause (Stas, 2026-12-06)."* Striking the row needs an amendment, and I propose none. Smaller fix: both fights' `on_end` gets a lost branch (`fell_on_bald_hill`, `fell_under_the_oak`), read by a `certain` Wendford scene.
> - §10, a surrender term the Narrator forgets: Story-space 1 says *"what they decide stays in the world, not in the DM's memory."* I back §16 item 10.
> - **Command on the human: within the bible.** Guardrail 8 binds the DM. Here the engine plays an SRD spell on a save the player rolled himself (guardrails 1 and 2), and the DM narrates what the engine did. One turn in a fight does not stop the human deciding first in every problem. Conditions:
>   - Line 6 names the caster. Story-space 9: *"A miss belongs to the one who stopped it."*
>   - The narration tells what the body did, never "against his will".
>   - The joke falls on the word or on Nell.
>   - Hold Person is the real passenger risk. The seat must show his save on every turn.
> - Russian, §11:
>   - Line 6, «Следующий ход снова свой»: whose turn is unclear. Proposed: «Следующий ход {Имя} снова делает сам.»
>   - Line 1 reads clumsily. Proposed: «Разрубить её можно изнутри самому или снаружи любому, кто дотянется.»
> - §16 item 8 (the human can be outvoted at dawn) is within the bible: it says the human decides first, not alone.
>
> **4. Names and the lore line.** Nothing new. «Ниц» is archaic, a priest's word, and suits a Fanatic. Still owed for the glossary: where the stress falls in Арахта, and that «Крёстная» declines as an adjective (Крёстной, Крёстную). The lore line is still owed, at T7.
>
> **5. Owed.**
> - **I owe:** every read's line and each scene header's order; the Godmother's record text; the lines in `the_fair_price`; the four Wendford scenes; the lore line; the glossary; the problem blocks.
> - **Stas owes me decisions on:** the fourth sleeper; the neighbour's record; the barrow-lights rows; the loss deed (bible).
> - **Lev owes:** the `the_fair_price` gate on the dawn deeds; the promise as a person read; a reader for `killed_hesta`; a corrected §4.4 (one-slot reads do not exclude each other by themselves).
> - **Yan owes:** whether The Way Back is on the Chapter 1 road.
> - **Vera owes:** her read of §11.

### 17.3 Vera, verbatim

The lines as she saw them: «Марен» and «Тэм» in the web, Nell saying «Брось» to Bren and «Беги» to Ilsa.

> 1. Что я поняла
>
> Идёт бой. Марен застряла в паутине. Её можно разрезать изнутри, то есть ей самой, или снаружи, кем-то, кто стоит рядом. Пока не разрежут, она не может сойти с места и хуже бьёт и уклоняется. Тэма, похоже, кто-то замотал в кокон, и он умер, пока его не освободили. Ещё есть Нелл: она говорит человеку одно слово, и он это слово выполняет. Брену она сказала «Брось», он уронил всё, что держал, и потерял ход. На следующем ходу я бы подняла меч. Ильсе она сказала «Беги», но Ильса устояла. Я бы сначала вытащила Марен из паутины, потому что Тэма уже потеряли.
>
> 2. Что я бы переспросила вслух
>
> - «Разрубить паутину: Марен». Кто рубит? Марен рубит свою паутину или кто-то рубит паутину на Марен? По строчке не понять, чьё это действие. Я решила, что это мой персонаж освобождает Марен, но не уверена.
> - «изнутри, а можно снаружи, любому, кто дотянется». «Дотянется» значит стоит вплотную? Или можно дотянуться копьём?
> - «Стряхнуть его не вышло» / «Ильса стряхивает его». Стряхнуть слово? Я поняла, что это значит «не поддаться», но спросила бы, отчего это зависит: от везения или от того, какой человек?
> - «Этот ход отнят». Кем отнят? Я поняла так: ход есть, но Брен им не распоряжается.
> - «в свой следующий ход Брен подчинится, один раз». Тут ясно.
> - Кто такая Нелл? Враг, ведьма? Из этих строк я не знаю.
>
> 3. Где я стала пассажиром
>
> Такого места не было. Каждый раз я понимала, что выбираю. Строчка «Разрубить паутину: Марен» на секунду заставила меня гадать, но я бы всё равно нажала её осознанно.
>
> 4. Где стало скучно
>
> Скучно не было, всё коротко. Дважды я перечитала «Разрубить её можно изнутри, а можно снаружи, любому, кто дотянется». К «любому» запятые ведут не туда, и фраза спотыкается. Слух режет повтор: «Разрубить паутину», а следом «Рубить паутину поздно», та же пара слов слишком близко. Улыбнулась я на «Брось», после которого «Брен роняет всё, что в руках». Сухо, точно и немного смешно.
>
> 5. Где я не поверила
>
> - «Тэм в коконе больше не шевелится. Это смерть.» Вторая фраза объявляет мне то, что я должна почувствовать сама. И откуда видно, что он мёртв, а не без сознания? Кокон, который перестал шевелиться, я бы читала как страшную неизвестность. Приговор от рассказчика эту неизвестность убивает.
> - «Брен роняет всё, что в руках». Если у него щит на ремне, его не уронишь, это не разжатые пальцы. Мелочь, но мне представился щит, который просто отваливается от руки. И потом мне предлагают поднять только меч. А щит? А остальное, что выпало?
> - «Ильса стряхивает его». Я не вижу тела. Как человек стряхивает с себя слово? Мотает головой, застывает, делает шаг и останавливается? Глагол есть, а движения нет.
> - Паутина и кокон, но кто их сплёл, нигде не видно. Если там паук или что-то похожее, он ни разу не шевельнулся. Сцена держится на одних состояниях, а тел в ней нет.

### 17.4 Review findings open against this redraw

One `/code-review high` round on the PR's first head (table #721). Facts were corrected in place: the two new records are 0130 and 0131 (0128 and 0129 are taken by open PRs), the recharge count, and the scope's stale pointers to the November design. Six design defects stay open (five from the review, one from Copilot) for Lev's answer pass, with §17.1:

1. **A sleeper the count kills, and the Godmother herself, get a `killed_<npc>` deed.** Main's death rule writes one for every creature placed with `npc` and names whoever acted last; §6, §7.4 and 0097 say no such deed is kept. Fix: say what the death rule does for a count death, and accept or exempt `killed_godmother`.
2. **The dawn decision can be skipped.** It sits in the last scene, and the Narrator may call `end_adventure` there with no `load_scene`. Fix: `end_adventure` is refused while a decision is open, the table puts the decision first, and §10 names the case.
3. **§8's wire shape for a read cannot carry rule 4's refusal.** `reads: [{id, if, unless}]` never tells the engine which person a read selects, so it cannot refuse placing him. Fix: the selected people ride on the wire, or the refusal is the table's.
4. **The fourth sleeper and the `held` list.** The child exists only when `went_round` holds, and `held` is one fixed list. Fix: the table drops from `held` anyone whose read does not hold, with a no-model row for three and for four sleepers.
5. **T8 cannot load before T9.** The pack writes the dawn deeds; their only readers are T9's Wendford scenes; rule 9 refuses the load. Fix: the four Wendford scenes ride in T8.
6. **Reads reach the engine only through `load_scene`, and a drawn scene is loaded by the draw itself** (Copilot, on §4.2). `the_fair_price` and the Wendford readers are drawn scenes, so their reads need a path at campaign start beside `draw` and `decision`. Fix: name that path in §8 and in T1.

Three smaller ones go with the same pass: `certain` loads after `soon`, so a `soon` entry in the zone makes it wait (0130); "can start now: T1" although half of T1 is table-crate work that waits on the cutover; scope exit row 11's bare stem "eight" would fail "eighteen".

## Sources

- `docs/scope/the-godmother-scope.md` as redrawn 2026-12-12; `docs/roadmap.md` (Order now, SRD tier 1); `tasks/srd-bestiary/ENG-53.md`; `tasks/cards-become-scenes/` (API-64, API-65, ENG-52, MAP-41, MAP-42, MAP-45).
- `docs/design/text-scenes-design.md`; `docs/design/cards-become-scenes-design.md` §3, §6, §8, §11; `docs/design/rust-table-design.md`; `docs/design/creation-and-prologue-design.md`.
- Decisions 0043, 0057, 0062, 0069, 0070, 0075, 0080, 0083, 0109, 0110, 0115, 0119, 0124; Proposed 0097, 0130, 0131; retired 0095, 0096.
- `crates/nat20-api-contract/src/scene.rs`, `envelope.rs` (`StartFight`); `crates/nat20-world/src/deck.rs` (the `soon` queue); `crates/nat20-table/src/pack/`, `seat_lines.rs`; `crates/nat20-devkit/src/main.rs`; `scenarios/the_silent_mill/scenes/s3_mill_yard.md`; `worlds/wend/map.json`, `npcs.json`, `deck/wendford.json`.
- The fork at 8e7a26e: `assets/registries/` (monsters, conditions, spells), `core/src/components/resource.rs`.
