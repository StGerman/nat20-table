# The Godmother (the lair under the Barrow Oak): system design

Status: accepted by Stas's `/lgtm` on table #721 (merged 2026-12-13) as redrawn on 2026-12-12; the pass of 2026-12-13 that folds his decisions of that day (§0) and the accepted prototype (`the-godmother-prototype.md`) waits for his `/lgtm` on its own PR. Decided by Stas on 2026-12-12 (17:28Z and 17:53Z, in the pack's thread, table #721), and Proposed until his `/lgtm`. Lev Neiman. First drawn 2026-11-24 (table #492, merged 2026-12-03); redrawn 2026-12-12 on main 5cecc6a at Stas's word (08:21Z); an answer pass the same day took Zoya's board, Vera's read and the review's findings; this pass folds Stas's decisions into the body. A line that ends "(Stas, 2026-12-12)" is one of those decisions and is no longer a question; §16 holds the three things that are still his. Scope: `docs/scope/the-godmother-scope.md`, redrawn by Yan in the same PR; its sixteen questions are answered by number in §3. Author's read: this page carries no verdict on itself. Zoya's board and Vera's two reads are quoted in §17 as they were given (decision 0069). §11 lines 2, 3 and 6 changed in this pass and Vera read them a third time (§17.7): she gets through, lines 2 and 6 pass, and she stops believing at the two death lines of line 3. A third review round is open in §17.8.

Decision drafts: 0097 (with the guarantee of §6 rule 13), 0130 and 0131 were each answered "ok" by Stas on 2026-12-12 and stay Proposed until the merge. 0134 (the surrender condition in a scene header, a refinement of 0115) and 0135 (a lost fight closes the pack) record two more of his decisions of that day and are Proposed with them. 0095 and 0096 were written for deck cards and are retired without ever being accepted.

Naming (Stas, 2026-11-23 and 2026-12-12): the hill folk call the spider the Godmother («Крёстная»), which is also the pack's name; the pack id is `the_godmother`. Her true name is Thrum («Трум»). It was Arachta («Арахта») until 2026-12-12, and the earlier rule that the name start with «Арах» is lifted with it. The Narrator knows the name, only Nell says it, and no mechanism reads it; how Nell came by it is scene text and Zoya's (§12). The Godmother is a beast: she never speaks and never yields. The map's `pack_slot` for `barrow_oak` is still `lair_of_arachas` (`worlds/wend/map.json`); the first content PR renames it with the assertion in `crates/nat20-world/tests/worlds.rs`.

What moved since November, in one list: Restrained is ENG-53's, not this pack's; Recharge (dice), monster spellcasting, forced action and Spiritual Weapon come in; a scene is one text file the Narrator stands (decision 0115) and deck cards are gone (0124); the table is Rust and the TypeScript leaves at CON-56; the Mill's end brings level 3 (0119); the quest «Камень A» is off the road, so the farm has four states.

## 0. Decisions of 2026-12-13, now drawn into the body

Stas, 2026-12-13 19:42Z, in the pack's thread: "yes to all" («везде да») on eight asks. They came from an outside reader's review of this PR that he brought on 2026-12-12 19:19Z; the facts it stands on were checked against the bible, this design and SRD 5.2.1 before he was asked. Decision 8 stopped the design until the prototype had been read. It has been: Zoya's second draft, read twice by Vera, was accepted by Stas on 2026-12-13 20:42Z as the pack's reference (`docs/design/the-godmother-prototype.md`), and table #721 merged the same day on his `/lgtm`. This pass, of 2026-12-13, draws the eleven decisions and that text into the body. Each item keeps his words and ends with where it now lives. Where this section and the body still disagree, this section wins.

1. **A second way under the oak, with no fight.** On `nell_doubts`, Nell helps the company carry the children out while Thrum is away from the chamber. The cost stays in the world: the Godmother lives, Nell is free, the farms keep the custom, and next winter it may come again. Overrides §3 question 11 ("The chamber has no way on but through the fight"), which broke the bible's Story-space 2: "It can be acted on, and a fight is never the only way through" (`bible/commandments.md`). Owed when the design reopens: the new outcome's deed, its readers, and what the dawn asks when nobody was judged. **Now in:** §2, §3 question 11, §4.2 rule 14, §5.3 rule 5, §7.4, §9, §10; rows N16 and N17.
2. **Fight 2 is accepted only on numbers.** The Godmother is a plain Giant Spider (AC 14, HP 26), her fall ends the fight, and the first sleeper dies at the end of round 4, so a company that ignores the children and kills her may save them all. The chamber's geometry (cocoons within reach at once, the Godmother deep, others in the way) and §14's 200 seeded fights with no model move to the first step of the build, and fight 2's shape is not accepted before that table is read. The stat block stays the SRD's. **Now in:** §7.2, §7.4, §13 (G0), §14; row N21.
3. **A seventh scene, working title Breakfast («Завтрак»).** Scene 6 under the oak asks what the company does with the guilty; scene 7 at the fold gate asks what it does with the innocent, in that order, with its own vote. This answers §16 item 1 with yes. A third count outcome, `no_sleeper_woke` (working id): the scene stays and its question changes to who goes to tell the mothers. **Now in:** §2, §5.3, §6 rule 7, §9, §16 item 1; rows N13 and N19.
4. **Children at a lost fight.** Lost on Bald Hill: their fate is unknown, and nothing in the world says they died then. Lost under the oak: the children still in the web die; the ones already cut loose live unless they died otherwise. This answers §16 item 2. **Now in:** §6 rule 15, §10; row N23.
5. **The engine takes the surrender.** When a header's surrender condition holds, the surrender happens and the Narrator tells it; it no longer waits for the Narrator to call it. The header gains `yielded` (fight 2: `[nell_hale]`). Decision 0134 is to be redrawn on this when the design reopens: its option B left the taking to the Narrator. **Now in:** §7.4, §8, §10, §14, decision 0134 (redrawn, option D); rows N14 and N20.
6. **The children's decision comes back for certain.** It gets a `certain` Wendford scene (0130) as Nell's fate has, with a variant for a dawn where nobody was judged. Gwyn's drawn scene may tell another detail later. **Now in:** §5.2, §5.3 rules 3, 5 and 7, §9; row N22. One thing in it is a question: §16 item 4.
7. **The death line.** §11 line 3 and main's death line are shown as one line at the seat, both events kept in the engine's record; and before the first death the scene gives a warning the player can act on, with no timer shown (the reviewer's sketch: a cocoon turns on its thread, a small hand presses against the silk from inside). Lines are Zoya's, read by Vera. **Now in:** §6 rules 3 and 14, §8, §11 line 3; rows N9 and N18.
8. **The design stops here.** Next is a literary prototype of all seven scenes by Zoya, with no engine in it, read whole by Vera. The build, the rows and any further design wait for that read. **Done:** `docs/design/the-godmother-prototype.md`, Parts A to C.

Three more answers, by decision cards Stas tapped in the morning-status thread on 2026-12-13 19:50Z (relayed by that thread; his words on the cards in guillemets):

9. **§17.8 goes to the build** («В задачи и /lgtm»): its open items are carried into the rows of the PRs that settle them; no fourth redraw. **Now in:** §13, the list under the table; §17.8 stays a list.
10. **§17.8 item 3, the human's trace where a vote can go against him** («Его собственная проверка»): it rests on a check he rolls himself, which no vote takes away. **Now in:** §15 row 10 (redrawn), §17.8 item 3.
11. **§17.8 item 5, loss readers** («Каждая, коротко»): the first company after a fall hears in full why the oak is closed; every later company hears one line. The world does not forget. **Now in:** §9, §17.8 item 5; row N24.

The prototype of decision 8 and Vera's two reads of it are in the repo: `docs/design/the-godmother-prototype.md` (Part A the player's text, Part B Zoya's notes, Part C Vera's reads). The old custom is accepted lore (Stas, 2026-12-13 20:14Z): a copper in the oak's roots, and a woman with a lantern takes the child to her table until the thaw, never named (§9).

Rule facts corrected in this pass, from SRD 5.2.1:

- Spiritual Weapon has Duration "Concentration, up to 1 minute", and so does Hold Person. Nell cannot hold both. §7.2, the fight 2 budget and the seeded table must count one at a time; the brain's choice between them is C2's.
- The Giant Spider's web: "AC 10; HP 5; Vulnerability to Fire damage; Immunity to Poison and Psychic damage". The Bludgeoning immunity §17.8 item 7 feared is the Ettercap's Web Strand, not this one; a mace or a quarterstaff cuts it.

Review: no `/code-review` round was run on this pass (decision 0137).

## 1. Summary

A party with a history in Wend walks into scenes that know it: who stands in the scene, who comes in round 3 and what the Narrator is handed to say depend on deeds the world already holds, and the engine says which held. Under the oak, children hang in the Godmother's web and from the end of round 4 one dies each round while she stands; the engine counts them, the table says each death as it happens, and a company that cuts first can bring every one of them out. At dawn the company decides what happens to Nell Hale, the human's word first, and on the next contract Wendford meets the party with that decision before anything else.

The retelling: "We cut two of the children out of the web and could not get to the third. At dawn I said where the reeve's niece goes, and a contract later Wendford had something to say about it."

The question the mechanism puts to the player, every turn of fight 2: this turn, a child or the spider?

One new system: a scene reads a deed (§4). Beside it: one block in a fight (§6), one mark on a drawn scene (§5.2), and four core rules that arrive with the monsters (§7).

Said early, to Stas, the two things in this pass that are mine and not his:

1. `from_round` moves from 3 to 4. The guarantee he asked for does not hold at 3 with four sleepers: the arithmetic is in §6 rule 13. The cost to the player: the count starts a round later, so a party that goes straight for the spider ends the fight before any child is at risk more often. The seeded table of §14 says whether the question survives; it may raise the number and may not lower it.
2. His question about the children at dawn needed a carrier, and the one I proposed was a decision in a scene of its own. He said yes on 2026-12-13: it is scene 7, Breakfast (§5.3).

Since 2026-12-13 the pack has seven scenes, and the oak has a second way with no fight (§0, §5.3, §7.4). The retelling for that way: "We promised the bread woman nothing, and by the time we got there the reeve's niece was cutting the children down herself. We carried them out while the spider hunted. She is still up there."

## 2. Records

Twenty rows. Deed ids are working ids; Zoya may rename any until the pack PR opens.

| Record | Who writes | When | Who reads | Where the player sees it |
| --- | --- | --- | --- | --- |
| The older deeds of scope §2 item 2 | already written on main | earlier contracts | a scene's reads (§4), once, at the load | a person who is or is not there; one sentence from the Narrator that names the cause |
| `scene_read`: which reads held, with each deed's `by`, day and contract | the engine | right after the scene loads | the table (who to place, which fight terms to send, which lines to hand over), Dina, the trace | only through the three effects above |
| `hesta_known` or `hesta_unnamed` | the engine, a typed check in scene 1's header | on its success or its failure | scene 3 (who leads the hill), scene 4 (whom the promise is made to) | Hesta or a neighbour leads fight 1 |
| Scene 2's decision: `cut_the_ewe_loose`, `went_round` or `back_way` | the engine, the choice's `remember` (§5.1) | when the decision is voted | scene 3: no surprise after `cut_the_ewe_loose`; scene 5: `went_round` brings a fourth sleeper, `back_way` brings surprise and keeps the round-3 arrival out | fight 1 opens with the hill ready; fight 2 opens unseen, or with one more child in the web |
| Fight 1's end: `bald_hill_yielded` or `bald_hill_to_the_end`; `killed_<person>` | the engine, the header's `on_end` and the death rule | at the party's win; at a death | scene 4: the promise is offered only after a yield; a read tells the empty hill otherwise | there is a captive to promise to, or there is not |
| `killed_hesta` | the engine's death rule, as on main | at her death in fight 1 | scene 4: one line read | one sentence on the hill that names who killed her |
| The promise (one deed a choice), then `nell_doubts` or `signal_fire_lit` | the engine, scene 4's decision and the check under its choice | when voted and rolled | scene 5: `signal_fire_lit` brings two Giant Wolf Spiders in round 3; the dawn: the promise is read against it, and one dawn choice opens only on `nell_doubts` | two more spiders; the captive at the fold gate, faith kept or broken |
| Fight 2's end: `nell_yielded` or `roots_to_the_end`; `killed_nell_hale` | the engine, `on_end` and the death rule | at the party's win; at her death | the dawn: Nell's decision is offered only on `nell_yielded`, and a read tells the dawn without her otherwise; `the_fair_price` (§3 question 9); Wendford (§5.2) | the decision comes, or Osric rides up to it |
| A lost sleeper: the event `held_lost`, and the person dead in the world's people | the engine's count (§6) | at the end of a round | the dawn: a dead person of `here` is not placed (0115's own guard); the people list on the next contract | the warning before the first loss (§6 rule 14), then §11 line 3 as one line at the seat, in the fight, at once (Stas, 2026-12-12 and 2026-12-13); who is missing at the fold gate |
| `all_sleepers_woke` or `a_sleeper_did_not_wake` | the engine's count | at fight 2's end, the party winning | the dawn: one read each | the dawn |
| `a_sleeper_died_by_our_hand` (working id; the `held` block's `by_hand`) (Stas, 2026-12-12) | the engine, in place of `killed_<person>` | when a held person dies to a blow a party member rolled | the dawn: one line read, in the children's slot before `a_sleeper_did_not_wake` | the blow is seen in the fight as it lands; the dawn names who dealt it |
| The dawn decision about Nell: `nell_sent_to_the_reeve`, `let_nell_go` or `nell_given_to_the_shrine` | the engine, the choice's `remember` | when voted | three drawn scenes at Wendford, each marked `certain` (§5.2) | the first thing Wendford puts to the party on the next contract |
| Scene 7's decision about the children: `children_given_back`, `asked_who_stands_godmother` or `left_pay_with_gwyn` (working ids; Stas, 2026-12-13) | the engine, the choice's `remember`; the third also runs `pay` | when voted, at the fold gate, on every way that brings a child out | one `certain` Wendford scene a deed (§5.2, §5.3); Gwyn's drawn scene at T9, for one later detail | what Wendford says of the children at an arrival there; later, one more thing from Gwyn |
| `no_sleeper_woke` (working id; the count's third outcome; Stas, 2026-12-13) | the engine's count (§6 rule 7) | at fight 2's end, the party winning, every held creature dead | scene 7's gate (§4.2 rule 14): the Breakfast with no child loads; one `certain` Wendford scene | scene 7 asks who tells the mothers |
| Who tells the mothers: `told_the_mothers_ourselves`, `sent_hesta_to_tell` or `left_the_telling_to_osric` (working ids) | the engine, the choice's `remember` | when voted, only after `no_sleeper_woke` | one slot of three line reads in the `certain` Wendford scene of `no_sleeper_woke` | what Wendford says of who came down the path |
| The warning: the event `held_stirs` (working name), in the fight's log only | the engine's count (§6 rule 14) | at the end of the round before the first loss, and right after each loss while a web still stands (§16 item 7, answered 2026-12-13) | the seat; the Narrator, who is handed the name | §11 line 3, first part: which child is next, with a whole round left to act |
| The other way under the oak: `carried_them_out` or `waited_under_the_oak` (working ids; Stas, 2026-12-13) | the engine, the choice's `remember` in the quiet scene (§7.4) | when voted | the gates of scenes 5, 6 and 7 (§4.2 rule 14); scene 7's children slot; one `certain` Wendford scene on `carried_them_out`; `the_fair_price` (§3 question 9) | no fight and nobody judged, or fight 2 with no child in the web |
| What the company tells Osric at the gate: `told_osric_the_road`, `told_osric_never_found` or `showed_osric_the_coppers` (working ids) | the engine, the choice's `remember` | when voted, only after `carried_them_out` | one slot of three line reads in the `certain` Wendford scene of `carried_them_out` | what the reeve has done with the answer by the next contract |
| `fell_on_bald_hill`, `fell_under_the_oak` (Stas, 2026-12-12) | the engine, the header's `on_loss` (§6 rule 11) | when no party participant stands | the pack's `closed_by`: the pack does not load in that world again; one `certain` Wendford scene each (§5.2) | what Wendford says to the next company in that world, and no way back under the oak |
| A forced turn (`turn_forced`), in the fight's log only | the engine | when a commanded creature's turn starts | the seat; the exit trace's count of turns the human lost | §11 lines 4 to 6 |

Cut since November: a deed for each lost sleeper (the dead mark on the person does that job with data the engine already holds); Snitt as a person on the slope (Zoya: it decides his fate, which the scope leaves out); the read of `wenna_saved` as a pay-off (every Mill win writes it, so it is a gate and no more); the fifth farm state.

Not kept: who saw a deed; the round a sleeper died in; a `killed_<person>` deed for the holder or a held person, the Godmother included (§6 rule 10; Stas, 2026-12-12); anything about the Hollow King. `party_ambushes` stays a session flag set by a rolled check, which is what 0115 lets the Narrator name surprise on.

## 3. The scope's questions, by number

1. **What a reading scene adds to the wire.** The reads live in the text scene's header, the line for each in the scene's text (§4.1). The table sends the header's reads with the scene's load; the engine evaluates them against its own deed book and logs `scene_read`, DM only. The engine must be the one: in a site session the table has no view of the deed book. Additive: one optional field on `load_scene`, one event kind (§8).
2. **The promise in scene 4.** A decision the seats vote on (§5.1), with a typed check under each choice: the vote picks the promise and writes its deed; the roll writes `nell_doubts` or `signal_fire_lit`. A check alone would leave "which promise" to the Narrator's reading of the table.
3. **Sleepers.** People of the scene's `here`, placed by the Narrator like anyone, neutral, in no initiative. From Initiative each is Restrained in a web of the Godmother's (§6). Cut loose: one attack against that web, the act that frees a webbed friend in fight 1. The scope's Out line "an attackable web outside the Giant Spider's stat block" is read narrowly: a sleeper's web is her own web, laid at the fight's start, and cutting it is her block's rule (Stas, 2026-12-12). Lost: one at the end of each round from a round the header names, while she is conscious; a lost sleeper is dead, and the table says so at once (§6 rule 3). A player view shows a sleeper as a named creature with a position, a health band and the Restrained condition; never the round or the order. Who is next is shown by the warning before the first loss and in no other way (§6 rule 14; Stas, 2026-12-13), and never as a number.
4. **Fight 2.** The round-3 arrival is a read (`if: signal_fire_lit`, `unless: back_way`) that carries an arrival; the table sends it with the fight and the engine places it (§4, §8). `standing_at_most` cannot watch one creature and yield another; `leader_down {godmother}` can, and she is down when it holds, so she never yields. An arrival's creatures join the fight's surrender list, so a surrender leaves no hostile spider behind (the November draft left two).
5. **The Web, Recharge, spellcasting, forced action, Spiritual Weapon.** Stat blocks are registry JSON. Recharge (dice) is code: a new recharge rule beside those core has (four variants, five registry strings; §7.1), rolled at the start of the creature's turn by core, surfaced by the adapter as a roll with an id (`rN`), DM view only. The web is a thing that can be attacked and holds ENG-53's Restrained until it is destroyed; probably code. Monster spellcasting is mostly JSON: a per-spell resource on core's existing `daily` recharge. Forced action is code. Spiritual Weapon is code: an effect with a position, not a creature (§7.2; Stas, 2026-12-12). What a player sees when Command takes a turn: §7.3.
6. **The Bald Hill farm.** Four states, three reads. Both brothers alive: the scene's base text, no read. Col dead, or Dunn dead: one person read each, the survivor standing in one Cultist's place under his own record, so his death is recorded. Both dead: one line read. Two states are prose only.
7. **Level 3 pregens.** Removed, and the offer to "start more experienced" is never made (Stas, 2026-12-12). Nothing is built, and no line of §11 carries it.
8. **Which records outlive the contract.** Every deed does, mechanically. Meant for later readers: both dawn decisions, fight 2's end, `killed_nell_hale`, the two sleeper outcomes, each dead sleeper in the people, the two loss deeds. Read only inside the pack: the rest of §2.
9. **Nell after the pack.** Zoya's answer, on this design's carrier: `the_fair_price` keeps coming, Nell leaves its `cast` (so her death never removes the scene), and she stands in it by a person read with only an `unless`, the four deeds after which she cannot be there: `nell_sent_to_the_reeve`, `nell_given_to_the_shrine`, `roots_to_the_end`, `killed_nell_hale`. One line read per outcome says who sits at the well now, or what it is to find her there. The text is Zoya's. Whether she is at the well in a world where a company fell is Zoya's too; the carrier is the two loss deeds in the same `unless`. Her record's `monster` and `attitude` do not change: the attitude step is out of scope.
10. **The roster for the exit pair.** Stas's own saved Wend party, levelled to 3 by the engine's level-up (Stas, 2026-12-12), both halves from copies of it. It must read on the exit build and hold a Mill deed and a road deed. It waits on `--roster` (table #715, open when last checked). Fallback: a committed roster written by a scripted run with no model on the exit build. A deed's `by` keeps its meaning, because no pregen replaces anyone.
11. **Fight 2 without a win.** The count writes its outcome only at a party win. A fight that carries `on_end` takes no flight (API-65), so the party wins or falls. A fall writes the fight's loss deed, the pack ends there and is closed in that world (§6 rule 11; decision 0135; Stas, 2026-12-12). The chamber has a second way with no fight (Stas, 2026-12-13; the bible's Story-space 2). It opens when the world holds both `promised_nothing`, the third promise of scene 4, and `nell_doubts`: then the quiet scene loads before scene 5 (§4.2 rule 14, §7.4). Without both, the way on is the fight.
12. **Arrival without a draw.** Decision 0130 and §5.2: an eligible drawn scene marked `certain` loads at an arrival with no roll and no pick, before the `soon` queue (Stas, 2026-12-12). The Narrator's draw by zone and moment is untouched for everything else. 0095's file order is withdrawn: there are no deck files to order.
13. **The layer for exit rows 4b and 4c.** A named gap: nothing on the Rust table plays one scene. Proposed: `nat20-dev play <adventure> --scene <id>` with `--roster` (§13 PR T6), a live Narrator and seats on one scene, on a saved party whose world holds the deeds the scene reads.
14. **The old `pack:check` rows.** Load refusals, in the Rust table's pack load (`crates/nat20-table/src/pack/`): every rule of §4.2 rule 9, §5 and §6 rule 13 that one pack and its world can show. A `cargo test` loads the pack and asserts no refusal and that slot and adventure id are equal (exit rows 1 and 8). Creature counts and XP budgets are prose in a text scene and no test can read them: the scripted fixtures of exit row 2 hold them.
15. **Decisions 0095, 0096, 0097.** 0095: retired, replaced by 0130. 0096: retired, replaced by 0131 (the promise and the dawn are decisions in pack scenes). 0097: stands, edited (the block travels with `start_fight`; a lost sleeper is dead and said so at once; the guarantee).
16. **Fight terms and the count.** Data the engine holds. The header's `held` block, `on_loss` and a read's arrival go from the header through the table with `start_fight`, never from the Narrator's words, exactly as `on_end` does today. Where a header's `on_end` has a surrender rule, the header may also carry the surrender condition and the table sends it the same way: a refinement of 0115 (decision 0134; Stas, 2026-12-12), used by both fights of this pack. Surprise stays the Narrator's term, with the one exception a read may make (§4.2 rule 4).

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
7. The table hands the Narrator the line of every read that holds, in header order. A read that selects something is always told. Of the line reads, the first two are told; the rest are handed over marked "held, not told". Zoya orders the header so the two a player must feel come first. A read held and not told is not owed: it is no paid row on her board and no debt either (Stas, 2026-12-12).
8. A deed counts as read only where a read or a draw names it in `if`. A deed named only in `unless` is a gate.
9. Load refusals. They bind a pack that carries reads; a pack with no `reads` in any header loads as on main, so an older pack on the same map is not refused for what it never promised (the Mill's `killed_gritch` has no reader and still loads). For a pack with reads: a read with no line in the text, or a line with no read; a selected person who is not a registry record; a deed a read names that nothing on the map writes; a deed a header of the pack writes that no read, draw or choice on the map names in `if` and no `closed_by` names. A header's writers are: a typed check, each branch of `on_end`, `on_loss`, the three deeds of `held`, a choice. The death rule is main's and is wider than any header: it writes `killed_<person>` for any creature placed with `npc`, in any scene, with or without `on_end`. The loader asks a reader only for the death of a person of `here` in a scene whose header carries `on_end`, the people of its `held` block excepted (§6 rule 10). A named person killed anywhere else still gets main's deed; whether that deed is owed a reader is a row on Zoya's board, not a refusal.
10. A scene reads deeds only. Flags keep their one job.
11. Reads that share one slot (one speaker, one sentence) are written so that at most one holds: each lists in its `unless` the `if` deeds of the slot's reads before it in the header. The engine knows no slot; the pack's own test does: for each slot of §9 it holds every pair of the slot's deeds together and asserts that exactly one read holds.
12. A person named by more than one read is placed when at least one of them holds.
13. A drawn scene carries its reads on its entry, not on `load_scene`. A draw loads its scene with no command from the table (cards-become-scenes design §8 rule 2), so the reads go to the engine once, with the entries at the campaign's start (its §11); the engine evaluates them at that load and logs `scene_read` as for any scene.
14. A scene's own gate. Stas's decisions 1 and 3 of 2026-12-13 need it, and it lifts §4.4's "a whole scene chosen by a deed" for this one shape. A pack scene's header may carry `if` and `unless`, the same two lists as a read. The table sends them with `load_scene`. The engine evaluates them at that load, against the deed book as it is then, and refuses a scene whose gate does not hold (`scene_gated`). The table then loads the next scene in the pack's order whose gate holds; the Narrator is never asked which. A gate picks a scene and changes nothing inside it. A gate that names a deed nothing on the map writes is a load refusal. This pack uses the gate three times: the quiet scene before scene 5; scene 6 under the oak, or Osric at the gate; scene 7 with children, or with none (§5.3, §7.4). The pack's own test loads the pack under each world of row N16 and asserts which scenes load, in order. How the Rust table walks a pack's scenes today was not re-read in this pass; the row that builds the gate settles it.

Any text scene may carry reads, a drawn scene included: that is how `the_fair_price` changes (§3 question 9).

### 4.3 What the Narrator says

The line is a sentence the Narrator can say or turn, written by the pack's author, and it names the cause. The Narrator is never asked to recall a deed: it gets the sentence with the deed's `by` and day beside it. Proposed as an item for Dina's check (decision 0110, a highlight and never a gate): `read_untold`, a read handed over as told that does not appear in the scene's narration.

### 4.4 Not built

Reads of flags; reads re-evaluated inside a scene; a whole scene chosen by a deed in any way but the gate of §4.2 rule 14; "any of" in a read (a slot's deeds take one read each, and at most one holds only because each read's `unless` says so, §4.2 rule 11: the deeds themselves can be held together, as Gwyn's six, the cairn's two, Nell's five and the salt's five can); a `slot` key on a read (`unless` does the job with no new field; the key is the next step if a sixth read listing five deeds proves too easy to get wrong); a read that changes a number (a DC, a round, a price).

## 5. A decision in a pack scene, and a certain reader

### 5.1 A decision in a pack scene (decision 0131, replaces 0096; Stas, 2026-12-12)

Rules:

1. A pack scene's header may carry one `decision`, in the drawn scene's own type (cards-become-scenes design §6), with its `problem` in the text. No `draw`.
2. The table sends it with the scene's load. The engine evaluates its choices at the load and its answer says whether a question is open (`scene_loaded.decision: open | none`, DM only); the table takes open or not open from the engine and holds no opinion of its own. `put_decision` puts an open question, in a campaign or in a site session. The Narrator puts it when an act would settle it; the table puts it first when the party proposes to leave the scene, and when the Narrator calls `end_adventure`. While the engine says open or pending, `load_scene` and `end_adventure` are both refused. The second refusal is the dawn's: it is in the pack's last scene, no `load_scene` follows it, and on main the table's `end_adventure` checks only for a fight and for the last scene (`crates/nat20-table/src/tools.rs`), so without it the Narrator could end the pack with the decision unasked.
3. Choices carry `if` and `unless` as today. A decision with no eligible choice is never open, and then neither refusal of rule 2 applies: a dawn with Nell dead puts no question about her and ends without one (a review finding, §17.1).
4. In a site session its effects may only `remember`, `check` and `pay`; any other is a load refusal.
5. A scene with a `decision` has no `on_end` and no `held` (a load refusal): its question is not settled by a fight.
6. The seats vote as at any decision (0124): the human first (0062), a tie to the human, whom `new_session` names for a site session. The human can be outvoted, at dawn too: the decision is the company's (Stas, 2026-12-12). The scope's goal is reworded to say so, and its row for a deed of the human's own is met by an earlier deed (§15).
7. A person who dies in a site session is marked dead in the site memory's people, so the next contract's people list and every `cast` see it.

Uses: scene 2 (the ewe, going round, or the back way for coin), scene 4 (the promise; its choices all need `bald_hill_yielded`), the dawn (Nell; its choices all need `nell_yielded`), and, if §16 item 1 is accepted, the children's scene (§5.3).

Engine work: API-64 and ENG-52 are both todo. If ENG-52 is written with the open question held by the session and not by the campaign, this is a few lines of it; written after, it is a PR of its own (§13 T3).

### 5.2 A certain reader at an arrival (decision 0130, replaces 0095; Stas, 2026-12-12)

Rules:

1. A drawn scene's `draw` may carry `certain: true`. At an arrival in its zone, an eligible `certain` entry loads with no roll and no pick, before the `soon` queue and before the draw. A `soon` entry that was due at that arrival stays in its queue and is next at the following draw in its zone.
2. A `certain` entry has `when: arrival`, a non-empty `if` and `once: true` (load refusals). So it never returns, and never stands in front of the pile twice.
3. Two eligible at one arrival: the one whose deed is older loads; the other is first at the next arrival there. The exception (Stas, 2026-12-13 21:46Z; §16 item 4): eligible `certain` entries whose deeds were written in one session all load at that arrival, one after another, older first, before the `soon` queue and before the draw. The set is the eligible entries whose deeds share the session of the oldest eligible deed; an entry whose deed is from another session waits as before. So a visit may load more than one scene. Goal for T4: it tells one session's deeds from another's with what a deed's record already holds; I have not checked that a deed carries its session. The record for this refinement of 0130 is owed (§16 item 4).
4. Everything else at an arrival, and every road and night draw, is the Narrator's draw and pick as cards-become-scenes has it.

Why before `soon`: on main an eligible `soon` entry is taken first and the draw returns it alone (`crates/nat20-world/src/deck.rs`), a visit loads one scene, and a party arrives at a place once a contract. After `soon`, one queued entry at Wendford would push the dawn's reader a contract away. The cost is the `soon` entry's, which can wait one arrival more.

Uses: eleven Wendford scenes. Five came on 2026-12-13 and are set out in §5.3: three for scene 7's deeds, one for `no_sleeper_woke`, one for `carried_them_out`. A loss deed's scene is told once, to the first company; what every later company hears is a line read (§9). The first six: one for each of the three dawn deeds about Nell and one for `killed_nell_hale` (Zoya's board: owed); these four can meet only as one dawn deed with her death, and rule 3 orders that. One for each loss deed, which a company meets only in a world where an earlier company fell.

Why not the `soon` queue, which main already has: it is filled by a choice's `add_card`, so it serves only a reader whose writer is a decision. `killed_nell_hale` and the loss deeds are written by the engine with no choice, and a site session holds no deck to add to.

### 5.3 The seventh scene: Breakfast (Stas, 2026-12-13)

Decided on 2026-12-13 (§0 items 3 and 6) and drawn from the accepted prototype. The proposal Stas answered is kept under this block as it was put; where the two differ, this block wins.

The pack has seven scenes. Scene 6, Dawn under the oak, asks what the company does with the guilty. Scene 7, Breakfast, at the fold gate, asks what it does with the innocent. Each has one decision and its own vote; 0131 rule 1 stands.

1. **Scene 6, Nell.** Its three choices and deeds are as in §2. The vote's rule is said in the world's words before the choice: the human says his first, then each of the company, and a tie goes his way. It sits in the decision's `problem` text, which the seat shows with the choices, so it does not rest on the Narrator's memory. The words are Zoya's; in the prototype Torva and Maren say them. Scene 7 says the rule again in a clause where its vote comes out even.
2. **Scene 7, the children.** Three choices, one deed each (§2): give each child back to its mother; ask at the gate, aloud, who will stand godmother this winter; leave the company's pay with Gwyn to feed the children through the winter (this one also runs `pay`). None is free. The first changes nothing but the address. The second makes every house answer in front of the hill. The third costs the contract's pay. The companions say each stake before the vote, as the prototype has them.
3. **Every deed of scene 7 comes back for certain.** One `certain` Wendford scene a deed (0130). Gwyn's drawn scene at T9 may tell one more detail later; it is no longer the only reader.
4. **No sleeper woke.** The count's third outcome is `no_sleeper_woke` (§6 rule 7). Scene 7 stays and its question changes to who tells the mothers. Three choices, as in the prototype: go down and tell them yourself; send Hesta down; leave it to Osric. One deed each (§2). The carrier is two files for one scene, because a decision has one `problem`: `s7_breakfast` carries `unless: [no_sleeper_woke]` and `s7_breakfast_empty` carries `if: [no_sleeper_woke]` (§4.2 rule 14; both ids are working ids). A choice that sends a dead person is not eligible: Hesta's carries `unless: [killed_hesta]`. The three deeds are read by one slot of line reads in the `certain` Wendford scene of `no_sleeper_woke`.
5. **A dawn where nobody was judged** (the second way, §7.4). Scene 6 under the oak does not load. In its place, at the fold gate, Osric asks after his niece. Three choices, as in the prototype: that she walked east, and by which road; that the company never found her; or nothing, and a walk up to the oak to show him the coppers. One deed each (§2). Then scene 7, with every child alive. The reader is one `certain` Wendford scene on `carried_them_out`, with one slot of three line reads for what Osric was told.
6. **Scene 7's children slot** is one slot of line reads (§4.2 rule 11), in this order: the `by_hand` deed, `a_sleeper_did_not_wake`, `all_sleepers_woke`, `carried_them_out`, `waited_under_the_oak`. The salt slot moves here from the dawn (§9).
7. **Two `certain` scenes from one night.** A win with Nell judged writes a deed in scene 6 and a deed in scene 7, and both readers are eligible at the same Wendford arrival. Both load at that arrival, the older first: Nell's scene, then the children's (Stas, 2026-12-13 21:46Z, §16 item 4; §5.2 rule 3 as refined). The children's answer comes back at the same visit as Nell's and not a contract later. A third deed of the same night with a `certain` reader (`no_sleeper_woke`) loads with them, in the order the deeds were written (the rule I follow, §16 item 4).

Owed by Zoya, from her Part B: in the second way Tansy lives, so its Breakfast needs its own bowl line.

The proposal as it was put on 2026-12-12, kept for the record. Its "until Stas decides" is over: layer 3 is built as above, and layers 1 and 2 still bind.

Stas, 2026-12-12 17:48Z: «Что мы будем делать с детьми, когда чудовище умрёт?» The families gave the children away because they cannot feed them; her death feeds nobody. Decided: this is the dawn's real question beside Nell's fate, and the dawn must not hand the children back as if the problem were solved.

What that needs, in three layers. The first two need no further decision.

1. **Lines, and they are Zoya's.** No line of the dawn, base text or read, says the children are home and the matter closed. The slots she has for the question exist already: the scene's base text, the read of the children's slot (`all_sleepers_woke`, `a_sleeper_did_not_wake`, `by_hand`), and the boy's mother in the salt slot, who already owes for salt on credit. I write none of them.
2. **Who checks it.** No test can read this. Lowest layer: a person, twice: Zoya's `read` of the pack against this rule, and Vera's read of a dawn narration sample at the exit (decision 0069), with her fifth section quoted.
3. **A decision, proposed.** A question the Narrator asks and the record does not keep is a choice the world ignores, and this table does not rely on the Narrator to remember an answer. So the dawn is two text scenes, each with one decision: under the oak, Nell's, as today; at the fold gate, the children's. Rules:
   - The children's decision sits in a scene of its own that every win reaches. Its choices carry no gate on Nell's fate, so a dawn without Nell still asks it, and every dawn has a question.
   - Each choice writes one deed by `remember` and may `pay` (§5.1 rule 4). None is free and none is simply right: each says in its own text what it costs the company or whom it leaves unfed. The stake is visible when the choice is made; a cost may arrive later.
   - Each deed has a reader on a later contract, or the pack does not load (§4.2 rule 9). The smallest: one slot of line reads in Gwyn's drawn scene, beside the lost child's line (T9). A deeper pay-off is a later quest's and a row on Zoya's board.
   - Which of the two scenes comes first is Zoya's. The last one carries the `end_adventure` refusal; the other, the `load_scene` refusal.
   - What the choices are, who stands at the gate and what anyone says: Zoya's and Stas's.

What it costs against 0131's "one decision a scene": nothing; rule 1 stands. The price is elsewhere: a seventh text scene where the scope says six; two votes back to back at the end of a long session, the second at risk of feeling like paperwork; its choices read by Vera; one slot of lines at T9. No engine work. The alternative that keeps six scenes turns 0131 rule 1 into a list of decisions put in header order: a queue of open questions in ENG-52, a list on the wire where API-64 has one, and both refusals over the queue; more engine work for the same two votes. The alternative with no decision is layers 1 and 2 alone: the question is told, and what the company answered is nowhere.

Until Stas decides, layers 1 and 2 bind and the rest of this page says "the dawn" for either shape.

## 6. The held and the count (decision 0097, edited; Stas, 2026-12-12, with the guarantee of rule 13)

Rules:

1. A text scene's header may carry one `held` block: the holder, the held people in order, the round the count starts from, and the three deeds. Holder and held are people of `here`, so their handles are their own ids. The Godmother has a registry record for that reason (Stas, 2026-12-12).
2. The table sends the block with a `start_fight` whose participants include the holder. From Initiative each held creature is Restrained in a web of the holder's, with no save. The held take no turn.
3. At the end of round `from_round` and of each round after it, while the holder is conscious, the first held creature still in its web dies: the engine logs `held_lost`, public, the creature dies through core's own damage path, and the person is marked dead. The death is said at once, in the fight (Stas, 2026-12-12). The seat prints one line for the pair (Stas, 2026-12-13): §11 line 3 for `held_lost`, and nothing more for the public `life_state {dead}` of the same creature that follows it. Both events stay in the engine's record and in the log, in that order. Main's own death line («{Имя} гибнет.», `crates/nat20-table/src/seat_lines.rs`) is left out for this pair only and stands for every other death. After the fight the scene's text has a companion open the cocoon and close it again (Zoya's; prototype, scene 5): that is where the body is told. No player view is changed and nothing is held back until dawn.
4. A held creature whose web is destroyed is safe from then on.
5. When the holder is not conscious the count stops and does not start again.
6. Cutting loose is the stat block's own rule: damage to the web. It is an attack and costs what an attack costs.
7. At the party's win the engine writes one outcome deed of three (Stas, 2026-12-13): `all_free` if no held creature is dead, `none_free` if every one is, `not_all` otherwise. In this pack they are `all_sleepers_woke`, `no_sleeper_woke` and `a_sleeper_did_not_wake`. `by` is the party's participants. A fight the party loses writes neither (rule 11).
8. The DM's view of the fight shows who is next and at which round's end. The scene's text carries one authored line that tells the table the children are going, said when the fight opens: the cost may land at the end of round 4, but the table hears the stake in round 1.
9. A held person whom a read selects (§4.2 rule 3) is held only when that read holds. The table drops from the block anyone `scene_read` did not select, keeping the order of the rest, before it sends `start_fight`; the engine refuses a `held` that names a creature not placed in the scene. So one header counts three sleepers in scene 5, or four after `went_round`. The fourth sleeper has a name and a registry record, Zoya's to write and Stas's to accept, because the count kills by name and the dawn has to say whose child it was (Stas, 2026-12-12).
10. The death rule and the held (Stas, 2026-12-12). On main the death rule writes `killed_<person>` for a named creature that dies, by whoever rolled the damage or, where the damage has no roll, by whoever acted last (`follow_blows`, `crates/nat20-api-server/src/session/cards.rs`). The count's damage has no roll, so left alone the record would name a party member for a death the web caused, and the Godmother would get a deed on every win that nothing reads. So the people of a `held` block, the holder and the held, are outside the death rule: no `killed_<person>` is written for any of them. A count death writes no deed; `held_lost` and the dead mark are its record. A held person killed by a blow a party member rolled writes the block's `by_hand` deed, with `by` that member. The holder's death writes none: it is a public event in the fight, and `nell_yielded` or `roots_to_the_end` is its record.
11. A lost fight (decision 0135; Stas, 2026-12-12). A header that carries `on_end` may carry `on_loss`, one deed, in a key of its own beside `on_end`. The table sends it with `start_fight`. When no party participant stands, the count stops, the engine writes that deed with `by` the participants, and the outcome deeds of rule 7 are not written. The pack ends there, and it is closed in that world: the pack's `adventure.json` names its loss deeds in `closed_by`, and the engine refuses to open a session of that adventure on a world whose deed book holds one (`pack_closed`). The next company in that world never loads the pack; a `certain` Wendford scene tells them the cause (§5.2). Why outside `on_end`: on main `on_end` is a list of `Surrender` and `Won` rules, and once the world holds any deed that list names the fight writes nothing (`EndWhen`, `crates/nat20-api-contract/src/scene.rs`). A loss put inside the list would be caught by that guard and would change what it means; beside it, main's `on_end` behaves exactly as today. No rule here serves a pack opened again after a loss: nothing reorders `held` for a sleeper already dead at the load, and nothing rereads a first outcome, because that load never happens. Until §16 item 2 is answered: at a lost fight 2 every held creature still in its web is marked dead, with no `held_lost` told, because nobody is left to see it.
12. From `held_lost` the seat no longer offers the cut on that creature's web (§11 line 2): an act that can change nothing is not offered.
13. The guarantee (Stas, 2026-12-12: «должен быть шанс пройти без гибели спящих»). A path with every sleeper alive exists for a level 3 party of four that also fights. Two checks carry it. (a) `from_round` is never less than the number of held creatures the header can send; a smaller one is a load refusal. (b) The scripted fight of §15, scope row 12, holds on the exit build.
14. The warning (Stas, 2026-12-13). At the end of round `from_round` minus 1, while the holder is conscious, the engine logs `held_stirs` (working name), public, with the handle of the first held creature still in its web: the one that dies at the end of round `from_round` if nothing changes. It carries a handle and nothing else: no round, no order, no count. It goes to every seat, and the seat prints §11 line 3's first part. The table hands the Narrator the same name, so the telling and the count never name different children. Between the warning and the first death lies one whole round, in which every member of the company has a turn. In this pack that is the end of round 3 for a death at the end of round 4. If the named creature is cut loose before that death and another web still stands, the engine logs `held_stirs` again for the one who is now next; that second warning leaves only what is left of the round. With `from_round` 1 the warning is logged at Initiative. Every later death has its warning too (Stas, 2026-12-13 21:46Z; §16 item 7). Right after each `held_lost`, while the holder is conscious and another web still stands, the engine logs `held_stirs` for the first held creature still in its web: the one that dies next if nothing changes. It is the same event with the same one field. What the company has between that warning and that death is the time the count leaves between two deaths, and no more. The second log on a cut holds for every warning, not only the first. So no death of the count comes without a `held_stirs` that named that creature before it.
15. The children at a lost fight (Stas, 2026-12-13; it answers §16 item 2). Lost on Bald Hill: nobody is marked dead, and no deed and no line says the children died then; their fate is unknown. Lost under the oak: every held creature still in its web is marked dead, with no `held_lost` told; a creature already cut loose lives.
16. A `held` block from which rule 9 dropped every held creature is not sent. That fight has no count and no warning and writes no outcome deed. It is fight 2 after `waited_under_the_oak` (§7.4): the children were carried out before it.

The arithmetic behind rule 13, for a reader to check. Every number from a stat block is from memory until C1 quotes the block.

- **When nobody dies.** At the end of round `from_round` any web still standing costs a child, whichever is first in the order. So no sleeper dies only if every web is destroyed, or the holder is down, before that round ends. The order, which players never see, does not matter to this.
- **Actions to cut one web.** A web has Armor Class 10 and 5 Hit Points. A level 3 character hits it about four times in five, and a hit of 5 or more destroys it: a d8+3 weapon does that seven times in eight. About 0.7 a try. Two actions a web is the budget; both fail about one time in eleven.
- **Sleepers.** Three; four after `went_round`. So 6 actions on webs, or 8.
- **What the party has.** Four actions a round. Fight 2's eight hostiles can take about four of them in the first rounds without landing a blow: two Giant Spiders' Webs, each costing a turn to cut out of, one Hold Person, one Command.
- **At `from_round` 3:** 12 actions, less 8 on webs, less 4 taken, leaves none to fight with. With three sleepers, 2. Round 3 was too early.
- **At `from_round` 4:** 16 actions, less 8, less 4, leaves 4: one character's whole fight. With three sleepers, 6.

So this pack's header says 4. Check (a) is the same sum without the enemy: two actions a web for N sleepers is 2N, a party of four has 4R actions before the end of round R, and R at least N keeps the webs to half of them.

The scope's constraint holds by construction, whatever the surrender terms: nobody dies at a fight's end, only at a round's, and never before the end of round 4. The seeded table (§14) may raise the number or change the line-up; under rule 13 it may not lower it.

A lost sleeper is dead in the engine's state, not "lost" in a record only. Vera asked in November whether the child was dead and whether she could still save him; the answer has to be the engine's, or the Narrator and Dina have nothing to hold the dawn to. The death goes through core's own damage path, as a hazard's does; the engine invents no rule on a creature (Rule 5).

## 7. Core, and Command at the seat

### 7.1 Order and what waits

Four core PRs, each with its rule and the monster that needs it (§13). Only C1 waits on ENG-53 (Restrained) being on `master`: the Web lays Restrained. C2 (monster spellcasting, the Cultists, Hold Person), C3 (forced action, Command) and C4 (Spiritual Weapon) lay no Restrained, by the blocks as I remember them; C3 and C4 each wait on C2, and C2 can start now. The table's pin follows each. Each PR's description quotes the SRD 5.2.1 block and says trait by trait what is built and what is left out, with a test in `core/tests/` per clause (exit row 9). Checked on fork `master` 8e7a26e: none of the four monsters, no Restrained, no Charmed; of the Fanatic's spells only Hold Person; `RechargeRule` has `Turn`, `Rest`, `Daily`, `Never`. The SRD text is in neither repo, so every block detail below is from memory until a core PR quotes it.

The Fanatic ships with her whole list (Stas, 2026-12-12). Light and Thaumaturgy are named in her list and ride the narrated-spell shell built in the own-hero milestone, which comes before this pack; they wait on that shell and on nothing here, and no PR of §13 builds them.

### 7.2 Goals for each rule

| Rule | Goals | Left out, with a note |
| --- | --- | --- |
| Recharge (dice) | the Web is spent when used and comes back only on its roll, at the start of the spider's turn; the roll is core's, carries a roll id in the engine log (Rule 4) and is in the DM's view only; the scripted brain uses the Web when it has it | nothing |
| The Web | a save, then ENG-53's Restrained until the web is destroyed; the web has the block's own Armor Class and Hit Points and can be attacked by anyone who can reach it, the held creature included; the engine can lay the same web with no save at a fight's start (§6) | climb speed, Web Walker, senses |
| Monster spellcasting | a monster definition lists its spells with uses a day; a cast spends a use; the brain chooses among what is left; the save's DC is the block's and never in a player view | nothing of the Fanatic's list: Spiritual Weapon is the row below, Light and Thaumaturgy ride the shell (§7.1) |
| Forced action | a failed save lays one word; on the creature's next turn core plays that word's act and nothing else, then the effect ends; the brain picks only words core has built; no API word in core (Rule 6) | any word core cannot play. Drop needs an item on the ground and a way to pick it up; if core has neither, Drop is left out and said so |
| Spiritual Weapon | an effect with a position and an owner, never a creature and never a summon: it has no Hit Points, takes no turn, stands in no initiative, nothing can target it, and it is in no surrender list and no count of who stands. Cast as a bonus action from the Fanatic's uses a day, leaving her action. When cast, and on each later turn of hers as a bonus action after a move of the effect within the spell's limit, it makes her melee spell attack against one creature next to the effect: core's roll, with an id. It ends with its duration, with the fight, when she is not conscious, and with her Concentration. It is a Concentration spell and so is Hold Person (SRD 5.2.1, §0), so she holds one of the two at a time: casting either ends the other. Which she casts is the brain's choice in C2; core's Concentration rule applies to her as to any caster, and if core has none for a monster, C2 says so. The brain uses the bonus action when it has one. No API word in core | casting it at a higher level; any other effect with a position. This builds the one spell; the second such spell shows what is general |

The test for Spiritual Weapon, in `core/tests/`, one per clause: the cast spends a use and the bonus action and leaves the action; the attack is refused against a creature not next to the effect; the move is capped; an attack that names the effect is refused, and no area damages it; the effect is gone when its caster drops. Lowest layer: a core test, no model.

### 7.3 What the player sees when Command takes a turn

Command takes one turn from the human, under the six rules below, and Hold Person is the first to leave Nell's list if the count of rule 4 says so (Stas, 2026-12-12). Each rule is a test without a model:

1. **The word before the turn.** When the save fails, a public event names the caster, the target and the word. The table says it at once (§11 line 4). The save is the player's own roll, shown as every save is; its DC is not (Rule 3).
2. **No menu on a turn that is not theirs.** On the forced turn the engine plays the act (Rule 4: no client resolves it). `legal_actions` for that actor offers nothing, the human's seat shows no options, and an AI seat's model is not called. The seat shows one line: what the body did, whose word it was, that there is nothing to choose this turn, and that the next turn is theirs (§11 line 6).
3. **One turn.** The effect ends with that turn. Nothing is left on the character but what the act did: a place, Prone, a blade on the ground.
4. **Counted.** The run report counts turns each seat lost to Command and to Hold Person. The signal for the next pass: the human loses more than two turns in fight 2 in Stas's half. Then Hold Person leaves Nell's list in this pack before Command does, because Paralyzed can take several turns and tells the player nothing new each time.
5. **A held turn shows its save.** While Hold Person is on a character, the seat shows that character's save at the end of each of their turns, as their own roll (Zoya's condition, §17.2). A held turn with nothing on the screen is a silent skipped turn.
6. **The body, not the will.** The forced-turn events carry the caster, the word and the act, so the table's line names who said the word (§11 line 6) and the Narrator tells what the body did. No table line says "against their will" (Zoya's condition); where the joke falls is scene text, and hers.

A goal for C3, from Vera's read: Drop lets go of what a hand holds, a weapon or a held thing, and never a shield on its strap; the seat then offers "Pick up" once for each thing on the ground (§11 line 7). If core cannot tell a held thing from a worn one, Drop is left out and said so.

A word that walks a character away from the child she was about to cut loose is a turn a player retells; a silent skipped turn is not, and rules 1 and 2 are what separate them. Whether the lines carry it is Vera's read, not mine.

### 7.4 Fights, as text and data

| Fight | In the text (the Narrator's terms, 0115) | In the header (the engine's) |
| --- | --- | --- |
| 1, Bald Hill, 575 XP, seven creatures | who stands where; surprise on `party_ambushes` | the surrender condition, at most two standing; `on_end`: surrender writes `bald_hill_yielded`, a win writes `bald_hill_to_the_end`; `on_loss`: `fell_on_bald_hill`; reads for the leader, the surviving brother and `cut_the_ewe_loose` |
| 2, the roots, 1050 XP, eight creatures | who stands where | the surrender condition, `leader_down {godmother}` with every hostile listed; `on_end`: surrender with `yielded: [nell_hale]` writes `nell_yielded`, a win writes `roots_to_the_end`; `on_loss`: `fell_under_the_oak`; `held`, with `from_round` 4; reads for the arrival, the surprise and the fourth sleeper |

**The surrender is the engine's to take (Stas, 2026-12-13; decision 0134, redrawn).** In both fights the header carries the condition and the table sends it. When the condition holds at a turn's end the engine ends the fight as a surrender, with no call from the Narrator, and the table hands the Narrator the fact to tell. The header's surrender rule carries `yielded`; in fight 2 it is `[nell_hale]`. The surrender deed is written only if every person in `yielded` is alive among those who gave up. With Nell dead when the Godmother falls the fight still ends there, `nell_yielded` is not written, and `roots_to_the_end` is.

**The second way under the oak, with no fight (Stas, 2026-12-13).** It needs two deeds: `promised_nothing`, the third promise of scene 4 ("Nothing. She walks up the path in front of you"), and `nell_doubts`, from the check under that promise. So it needs a captive, and so `bald_hill_yielded`; the captive may be Hesta or the unnamed neighbour. With both held, the quiet scene loads before scene 5 (`s5_quiet_oak`, a working id, with `if: [promised_nothing, nell_doubts]`). It is a text scene with one decision, no `held` and no `on_end` (§5.1 rule 5). Nell has had the night. Thrum is out hunting and is not placed. The children are carried out with no roll and no fight. The decision has two choices:

| Choice | Deed | What loads next | What it makes impossible |
| --- | --- | --- | --- |
| Carry the children out with Nell, and go | `carried_them_out` | Osric at the fold gate (`if: [carried_them_out]`, §5.3 rule 5), then scene 7 with every child alive. Scene 5 and scene 6 under the oak carry `unless: [carried_them_out]` and do not load | fight 2 and all it writes: `nell_yielded`, `roots_to_the_end`, `killed_nell_hale`, the three sleeper outcomes, `held_lost`, the `by_hand` deed, `fell_under_the_oak`; the three dawn deeds about Nell and the four Wendford scenes on her; the arrival and the surprise read |
| Carry them out, then wait under the oak for the Godmother | `waited_under_the_oak` | scene 5 as fight 2 with no child in the web (§6 rule 16), then scene 6 and scene 7 as after any fight | the count, the warning and the sleeper outcomes; a child marked dead at a lost fight |

What it needs from the rest: scene 4's two deeds and the scene gate (§4.2 rule 14), nothing else. Every read of scenes 1 to 4 plays as on the other way. `signal_fire_lit` cannot be held here, because one check writes it or `nell_doubts`. On the first choice the reads of scene 5 (the cairn's, and Nell's slot from `the_fair_price`) are not told; Zoya may move one line of them into the quiet scene. The Godmother lives. Nell walks east and is in no later scene of the pack, and `the_fair_price` gains `carried_them_out` in her `unless` (§3 question 9) unless Zoya wants her back at the well. The cost is in the world and the player hears it at the gate ("She is still up there"). Its reader in this pack's PRs is the Wendford scene on `carried_them_out`. "Next winter it may come again" is a row on Zoya's board for a later quest and has no carrier here. Who else is in the quiet chamber, and where Nell and the others stand in a fight after the wait, is story: §16 item 6.

**What the prototype's Godmother does, and who carries it.** The prototype is prose. Block facts are from memory until C1 quotes the block.

| In the prototype | The SRD block and the engine | The Narrator's telling only |
| --- | --- | --- |
| She goes up her thread into the roof and waits there | the block has a Climb Speed and Spider Climb. §7.2 leaves both out today, so in the engine she stands on the floor | the thread, the roof, the waiting. There is no thread in the block |
| She puts two turns of silk round a fighter's sword arm | the block's Web, on its Recharge: a save, then Restrained until the web is cut (C1) | which arm |
| She settles on a cocoon | a move to a place. The count kills by the header's order, not by where she stands | that she sits on the child the warning named; the table hands the Narrator that name (§6 rule 14) |
| She drops on the one who carries the light, and the lamp rolls away | a move and a Bite on a target the scripted brain picks. No pounce, no Prone, no light: vision is out of scope | the drop, the lamp, the shadows. The brain does not know who carries a light |
| Her thread is cut and she is grounded | nothing. A thread that can be cut is a new thing on the creature, beyond the block | all of it, and only where it contradicts no engine state |
| Her fall ends the fight | `leader_down {godmother}`, taken by the engine | - |

The prototype's lists of three inside the fight ("Go for the Godmother", "Cut Moll down") are prose too. In a fight the seat offers the acts `legal_actions` gives, the cut of §11 line 2 among them. Nothing is added to the creature beyond the SRD block without Stas's yes: the thread, the climb and the light-bearer are §16 item 5, and none is built.

**The chamber's geometry is a gate (Stas, 2026-12-13).** Cocoons within reach from the entrance in the first round. The Godmother at the far end; in the telling, in the roof and on her thread. The other hostiles between. It is drawn first, as G0's fixture (§13). Fight 2's shape is accepted by Stas on G0's table of 200 seeded fights, before any content PR for scenes 5 to 7.

Fight 2's budget line stands with Spiritual Weapon in it, counted one Concentration spell at a time: while the weapon is up Nell has no Hold Person, and the reverse (§0, §7.2). So the four actions "taken" in §6's arithmetic hold a Hold Person or the weapon's attacks from her, never both, and the seeded table runs her brain that way. The weapon is an effect and adds no creature, so eight stays eight; and a creature's challenge is for its whole block, the weapon included (from memory), so 1050 XP stays 1050. What it does add is one attack a round on Nell's bonus action. The seeded table of §14 and the scripted fight of the guarantee both run with it on; if they show fight 2 heavier than the line means, the line-up changes in content, not the spell.

The Godmother is a registry record of her own, beside the people of scope §2 item 9 (Stas, 2026-12-12). That makes her a person of `here`: the guard holds the opening until she stands, and her handle is her id, which `held` and `leader_down` both need.

## 8. Contract

Goals: (a) the DM can always see which reads held and why; (b) no player view gains a deed, a read, a round, an order or a DC; (c) a decision in a pack scene looks to a seat exactly like one on the road; (d) a seat is never offered an act the engine will refuse; (e) every change is additive, and a scene written before it loads unchanged.

| Change | Proposed shape | DM | Owner | Others | Kind |
| --- | --- | --- | --- | --- | --- |
| Scene reads | `load_scene.reads: [{id, if, unless, here}]`, where `here` is the people the read selects and is absent on any other read; the same `reads` on a drawn scene's entry (API-64's entry type, sent with the entries at the campaign's start), because a draw loads its scene with no `load_scene` from the table (§4.2 rule 13); event `scene_read {scene_id, holds, reads: [DeedDm]}` in both cases | yes | no | no | additive; new event kind |
| A read's person | `place_creature` with `npc` is refused for a person named in the `here` of the loaded scene's reads when none of those reads holds. The engine can refuse because the people ride on the wire; an arrival and a surprise term stay off it, because the table sends them itself with `start_fight` | - | - | - | new error reason |
| A fight the party loses | `start_fight.on_loss {deed}`, beside `on_end` and outside its rule list (§6 rule 11) | scenario data | none | none | additive |
| A closed pack | `new_session.closed_by: [deed]`, from the pack's `adventure.json`; the session is refused with `pack_closed` when the world's deed book holds one | scenario data | none | none | additive; new error reason |
| The surrender condition from the header, taken by the engine (decision 0134, redrawn 2026-12-13) | `start_fight.surrender` as on main, with one optional flag that says the condition came from the header (working name `taken: true`): when the condition holds at a turn's end the engine ends the fight as a surrender on its own. Without the flag the Narrator calls it, as on main. The surrender rule's `yielded` list goes from the header as it does from a scene file (0134 says the wire has it; not re-read in this pass) | scenario data | none | none | additive |
| A scene's gate | `load_scene.gate {if, unless}`; refused with `scene_gated` when it does not hold (§4.2 rule 14) | yes | no | no | additive; new error reason |
| The warning | event `held_stirs {handle}`, logged at the end of round `from_round` minus 1, after each `held_lost` while a web still stands, and again if the creature it named is cut loose before its death (§6 rule 14) | yes | yes | yes | new event kind, public |
| The third outcome | `start_fight.held.none_free`, one more deed beside `all_free` and `not_all` (§6 rule 7) | scenario data | none | none | additive |
| Ending with a decision open | `scene_loaded.decision: open \| none`, so the table refuses `end_adventure` only on the engine's word (§5.1 rule 2); `end_adventure` itself is the table's tool and is not on the wire | yes | no | no | additive |
| Arrivals | `start_fight.arrivals`, in the scene file's `Spawn` type with a round; their creatures join the fight's surrender list | scenario data | none | none | additive |
| Held | `start_fight.held {holder, creatures, from_round, all_free, not_all, by_hand}`, sent without anyone whose read did not hold and refused if it names a creature not placed (§6 rules 9 and 10); the DM's fight view gains `held {next, at_round_end, dead}` | yes | none | none | additive |
| A loss | event `held_lost {handle}`, logged before the `life_state {dead}` it causes, which stays public as on main | yes | yes | yes | new event kind, public |
| A decision in a pack scene | `load_scene.decision`, in API-64's entry type; `put_decision` in a site session; `new_session.human`; reject reason `decision_open` on `load_scene` | `CardDm` | `CardPlayer`, after it is put | the same | additive, on API-64 |
| A certain reader | `certain: bool` on the drawn-scene entry's `draw` | yes | no | no | additive, on API-64 |
| The web | a target with a handle; players see its name and health band, never its Armor Class or Hit Points | full | band | band | additive |
| A recharge roll | a roll event with its id | yes | no | no | additive |
| A forced turn | a public event when the word is laid and one when it takes the turn, `{actor, by, word, act}`, and for a dropped hand what fell, so the seat can offer to pick it up; `legal_actions` on that turn has no options | yes | yes | yes | new event kinds |
| An effect with a position | the fight view gains the effect's name, owner and position; its attack is its owner's attack event; never its attack bonus or its remaining time | full | name, owner, position | the same | additive |

`held_lost` and the forced-turn events carry handles and a word and nothing else: facts of the fiction, like a death. Each change takes the next free version after `1.0.0-dev.82`, in its own PR, in Rule 1 order, with a row in the visibility table. I do not edit the contract; the implementing thread does, and shapes the last four rows after the core PRs show what core gives.

## 9. Carrier for each owed row

From the scope's list and Zoya's boards of 2026-11-24 (in git history) and 2026-12-12 (§17.2). Her carriers are taken (Stas, 2026-12-12) except where a line says otherwise.

| Owed | Carrier | Kind |
| --- | --- | --- |
| `snitt_yielded`, `yard_to_the_end` and the six Wendford answers | scene 1, Osric (the three `snitt_yielded` answers); scene 2, an unnamed kinsman (the three `yard_to_the_end` answers). Snitt is not placed | line, one slot each |
| `heard_of_the_low_fires` and the other five `gwyn_news` deeds | scene 2, Gwyn: one slot, six reads, each with the deeds of the earlier ones in its `unless` (§4.2 rule 11; the same holds for the cairn's, Nell's and the salt's slots below) | line |
| `killed_col`, `killed_dunn` | scene 3: two person reads, one line read | person, line |
| `col_owes_blades` | scene 3 | line |
| `robbed_cairn`, `left_the_cairn_stones` | scene 5 | line |
| Nell's four deeds from `the_fair_price`, and `wendford_turned_cold` | scene 5, where the party faces her: one slot. The Way Back, which writes them, is on the Chapter 1 road before this pack (Stas, 2026-12-12), so a v1.0 company can hold them; no second carrier | line |
| The five `salt_on_credit` deeds | the dawn, the boy's mother, all five in one slot; the same note on The Way Back | line |
| `wenna_saved` | scene 1, a person read. A gate, not a pay-off | person |
| `went_round` | scene 5: a person read on a fourth sleeper, who has a name and a record (§6 rule 9). It changes fight 2's numbers (§6 rule 13, §14) | person |
| `back_way` | scene 5: a surprise read, and the `unless` of the arrival | surprise, arrival |
| `hesta_known`, `hesta_unnamed` | scenes 3 and 4. The neighbour who leads the hill when Hesta is unnamed stays an unnamed Cultist, so `hesta_unnamed` places nobody and is a line read (Stas, 2026-12-12) | person, line |
| `nell_doubts` | a dawn choice only it opens. No scene 5 line: it would change nothing | choice |
| `roots_to_the_end`, `bald_hill_to_the_end` | the dawn and scene 4: one line read each | line |
| The human makes a deed and meets its reader in one pair | scenes 2 and 4, the human's word first; read in scenes 3, 5 and the dawn | decision, then person, arrival or surprise |
| The dawn decision about Nell; `killed_nell_hale` | four `certain` scenes at Wendford (§5.2) | drawn scene |
| The children once she is dead (Stas, 2026-12-12 and 2026-12-13) | scene 7's decision: three deeds, each read by a `certain` Wendford scene; Gwyn's drawn scene at T9 tells one more detail (§5.3) | decision, drawn scene |
| No sleeper woke | `no_sleeper_woke` gates scene 7's second file, where the question is who tells the mothers; its `certain` Wendford scene reads the three answers in one slot (§5.3 rule 4) | scene gate, decision, drawn scene |
| The second way under the oak | the quiet scene's decision; `carried_them_out` gates scenes 5, 6 and 7 and is read by one `certain` Wendford scene, with Osric's three answers in one slot (§7.4, §5.3 rule 5) | scene gate, decision, drawn scene |
| A company that fell, for every company after it (Stas, 2026-12-13) | the first company hears the loss deed's `certain` scene in full, once. Every later company hears one line: a line read on the loss deed in a Wendford arrival scene that is not `once`. Which scene is Zoya's; she writes the line so it also stands after the full telling | drawn scene, line |
| The old custom (lore; Stas, 2026-12-13 20:14Z) | a copper in the oak's roots, and a woman with a lantern takes the child to her table until the thaw; she is never named. It is the lore line of T7, Zoya's to word. No mechanism reads it: it is base text in scenes 1 to 4 and in the mouth of Joss's mother in scene 7, so it is said in every world | lore line, base text |
| The miller's yard, as the prototype says it (scene 2, the goblin on the wall) | the kinsman's slot above, on `yard_to_the_end`: a read that shows only if the deed is held. Not held: he sells the back way and names no cousins; the choice and its price do not change | line |
| The bridge debt (scene 3, Col) | the read on `col_owes_blades` above. Not held: Col owes nothing and the Narrator is not handed the line. Scene 3 carries the fight, so its three ways are the Narrator's offers and not a vote (§5.1 rule 5); striking the debt writes no deed in this design | line |
| The salt man (scene 7, Joss's mother) | the salt slot, moved from the dawn to scene 7: the five `salt_on_credit` deeds of The Way Back, one read each. Not held: she looks at her son and says nothing of salt. What she says of the custom is base text and is always said | line |
| A lost child on the next contract | the dead mark in the people, and one line read on `a_sleeper_did_not_wake` in Gwyn's drawn scene on the road, at T9 (Zoya: an absence is not a cause anyone hears; which scene is hers) | existing data, line |
| The promise at the dawn | a person read, the captive at the fold gate, one read a promise deed (§4.2 rule 12). A person read is always told, so the dawn holds two line reads at most, the children's slot and the salt's. Where the captive is the unnamed neighbour it is a line read, and Zoya puts it first | person, or line |
| `killed_hesta` | scene 4: one line read | line |
| A sleeper killed by the company's own blow | the dawn: one line read on the `held` block's `by_hand` deed, first in the children's slot (§6 rule 10) | line |
| `the_fair_price` after the dawn | Nell stands at the well unless `nell_sent_to_the_reeve`, `nell_given_to_the_shrine`, `roots_to_the_end` or `killed_nell_hale` (§3 question 9) | person, line |
| `saw_the_barrow_lights`, `passed_the_barrow_lights` | no carrier in this pack: the row goes to whichever quest next goes to the barrows (Stas, 2026-12-12) | - |
| Fight 1 or fight 2 lost | `on_loss` in each fight's header; the pack closed in that world by `closed_by`; one `certain` Wendford scene each (§6 rule 11) | closed pack, drawn scene |
| `killed_gritch`, MAP-13's deed, Snitt's fate, the Hollow King | no carrier here: out by the scope | - |

## 10. Failure

- **No world, or none of the deeds.** §4.2 rule 5: the base scene plays.
- **A read, a line, a person or a deed that does not match.** A load refusal (§4.2 rule 9); the pack does not start.
- **A `from_round` smaller than the number of held.** A load refusal (§6 rule 13).
- **The Narrator does not place a person a held read selects.** The guard refuses the opening, as for any person of `here`.
- **The Narrator does not send a surrender term, or does not call the surrender.** Neither is needed: the header carries the condition, the table sends it, and the engine takes the surrender when it holds (decision 0134, redrawn; Stas, 2026-12-13).
- **The Narrator does not tell a surrender the engine took.** The fight has ended and the deed is written whatever is told. An untold surrender is a highlight for Dina, not a lost choice.
- **Nell is dead when the Godmother falls.** The fight ends, `nell_yielded` is not written because she is not among the yielded, and `roots_to_the_end` is (§7.4).
- **A scene's gate does not hold.** `load_scene` is refused with `scene_gated`, and the table loads the next scene in the pack's order whose gate holds (§4.2 rule 14).
- **The world holds `promised_nothing` and not `nell_doubts`.** The quiet scene does not load. Scene 5 is the fight.
- **The company carries the children out and goes.** No fight 2, no scene 6 under the oak, no deed about Nell. Osric asks at the gate, then scene 7 (§7.4).
- **The company waits for the Godmother and falls.** `fell_under_the_oak` is written and the pack is closed. No child is marked dead, because none was in the web (§6 rules 15 and 16).
- **The sleeper the warning named is cut loose before the round ends.** The warning is logged again for the one who is now next (§6 rule 14).
- **No sleeper woke.** Scene 6 plays as after any win. Scene 7 loads its second file and asks who tells the mothers (§5.3 rule 4).
- **The Narrator gives the Godmother's stat block another handle.** It cannot: she is a person of `here`, placed under her own id.
- **No dawn choice about Nell is eligible.** The scene has no question, the engine says `none`, and `end_adventure` is not refused (§5.1 rules 2 and 3).
- **The seats do not answer a decision.** The road's fallback applies and the log says so; a deed written by a fallback does not count toward an exit row.
- **The model does not answer on a forced turn.** Nothing waits on it: the engine plays the turn.
- **A sleeper dies to the party's own spell.** It counts as not woken, and writes the `by_hand` deed with the one who dealt it; a count death names nobody in any deed (§6 rule 10).
- **The party falls in a fight.** The count stops, the fight's loss deed is written, no sleeper outcome is written, no later scene is played, and the pack is closed in that world (§6 rule 11, decision 0135).
- **A company comes to the oak in a world where one fell.** The pack does not load. Wendford's `certain` scene has told them why, or tells them at their next arrival there.
- **The Narrator ends the adventure at dawn without the decision.** It cannot while the engine says a decision is open: the table puts the decision first (§5.1 rule 2).
- **The table sends `held` with a sleeper who was not placed.** `start_fight` is refused (§6 rule 9); nobody is counted who is not in the scene.
- **A `soon` entry is due at Wendford with the dawn's reader.** The `certain` reader loads; the `soon` entry waits for the next draw in its zone (§5.2 rule 1).
- **Core cannot hold a web as a thing with Hit Points.** Then §6 rule 6 has no carrier and this design comes back before the pack is written; that is why that core PR is first.
- **Core cannot hold an effect with a position.** Then C4 says so before the pack is written, and the Fanatic's list goes back to Stas: he decided she ships whole.

## 11. Player-facing lines (for Vera, alone)

The table's own words. No scene text is drafted here. Restrained's own words («в путах», `crates/nat20-table/src/seat_lines.rs`) are ENG-53's and the bestiary's; line 1 replaces them only where a web is the cause. `{Имени}` is the name in the dative, which the party's name forms hold. Lines 2, 3 and 6 changed on 2026-12-12 after Vera's second read and Stas's decision, and go to her again before the content PR.

1. A character is caught in the web.
   - "{Name} is caught in the web and can't leave the spot. Striking is harder, and being struck is easier. The web can be cut, from inside or by anyone who can reach it."
   - «{Имя} в паутине: с места не сойти, бить труднее, уклоняться тоже. Разрубить её можно изнутри {самому|самой} или снаружи любому, кто дотянется.»
   - The Russian of the second sentence is Zoya's (§17.2). «самому» or «самой», and «сам» or «сама» in line 6, follow the character; if the party's name forms do not carry that, both lines come back for a wording with no such form.
2. The option. One for each other creature's web in reach, and one of its own for a character who is in a web.
   - "Free {Name} from the web"
   - «Высвободить из паутины: {Имя}»
   - "Cut yourself out of the web"
   - «Разрубить паутину на себе»
   - The first was «Вырубить из паутины», which Vera heard as "knock out" (§17.5).
3. A sleeper is next, and a sleeper is lost (Stas, 2026-12-13). Two lines, one for each event. The English follows the accepted prototype, scene 5. The Russian of both is a working text: Zoya sets it and Vera reads it before T5 ships.
   - The warning, at each `held_stirs` (§6 rule 14): before the first death and, since Stas's answer of 2026-12-13 (§16 item 7), after each loss while a web still stands. No number and no timer. The sentence is the same each time; Vera has not read it in its second and third use.
   - "A cocoon turns on its thread: {Name}. A small hand presses against the silk from inside."
   - «Кокон поворачивается на нити: {Имя}. Изнутри в шёлк упирается маленькая ладонь.»
   - The loss, at `held_lost`. It is the one line for this death: main's «{Имя} гибнет.» is not printed after it for this creature (§6 rule 3). With it, the option of line 2 for that web leaves the seat (§6 rule 12).
   - "{Name}: the hand lies flat on the silk and does not push."
   - «{Имя}: ладонь лежит на шёлке и больше не толкает.»
   - Not a table line: after the fight a companion opens the cocoon at the face, looks, and closes the silk again. That is scene text, Zoya's, and it is where the death is told as a body.
4. A word is laid.
   - "{Caster} says one word to {Name}: "{Word}". {Name} could not shake it off: on the next turn the body will obey, once."
   - «{Кто} говорит {Имени} одно слово: «{Слово}». Стряхнуть его не вышло: в свой следующий ход {Имя} подчинится, один раз.»
5. A word is shaken off.
   - "{Caster} says one word to {Name}: "{Word}". {Name} shakes it off."
   - «{Кто} говорит {Имени} одно слово: «{Слово}». {Имя} стряхивает его.»
6. The forced turn. The character and what the body does come first, the caster is named as the one whose word it is (Zoya's condition), and the line says nobody chooses this turn.
   - "{Name} {act}: so commands the word {Caster} speaks. There is nothing to choose this turn; the next one {Name} takes on {his|her} own again."
   - «{Имя} {действие}: так велит слово, которое говорит {Кто}. В этот ход выбирать нечего, следующий {Имя} снова делает {сам|сама}.»
   - It was «Этот ход отнимает {Кто}: …», which Vera read as the turn being the caster's (§17.5). The word itself is not repeated: line 4 said it, and she found the second time one too many.
   - The words and acts: "Approach" / «Подойди»: "walks toward the voice" / «идёт на голос». "Drop" / «Брось»: "drops what is held in hand" / «роняет то, что держит в руках». "Flee" / «Беги»: "runs" / «бежит прочь». "Grovel" / «Ниц»: "falls flat" / «падает ничком». "Halt" / «Стой»: "stands still" / «стоит на месте».
7. The option after a Drop, only if core builds Drop.
   - "Pick up: {item}"
   - «Поднять: {предмет}»

No line offers a more experienced start: the pregens and the offer are removed and never shown (Stas, 2026-12-12). A pack closed in a world is not offered there, so it needs no line of its own; if the implementing thread finds the table can only refuse it, that refusal is one more line and one more read of Vera's.

## 12. Out, and not built

As the scope's §3. Chosen not to build, beside §4.4:

- A deed for each lost sleeper; a marker deed for the Godmother's death.
- A change to Nell's `attitude` or `monster` after the pack.
- A second surrender condition in fight 2 for a doubting Nell.
- A deadline the players see as a number. The stake is told, and each loss is a public event.
- Any player view that keeps a held creature's death back; the proposal to say it only at dawn is dropped (Stas, 2026-12-12).
- A `killed_<person>` deed for the people of a `held` block (§6 rule 10).
- Level 3 pregens, the offer and the warning (Stas, 2026-12-12).
- A pack opened again in a world where a company fell, and every rule that would serve it (§6 rule 11).
- A replay of the pack on a world where it was won: the world keeps first outcomes, as on main.
- A draw, a pile or people views inside a site session.
- A list of decisions in one scene (§5.3).

Zoya's, and not designed here:

- How Nell came by the name. She has put her palm on the oak's roots and named the hum under the ground; the spider told her nothing («Её зовут Трум.» «Откуда ты знаешь?» «Приложи сюда ладонь.»; Stas, 2026-12-12). It is scene text, the world does not say whether she is a priestess or a girl who sat too long in the dark, and no mechanism reads either.
- The tone (Stas, 2026-12-12): post-dark fantasy, where horror has become a given, decent people keep a monstrous thing going for reasons anyone would understand, kindness matters even when it comes too late, and humour, ordinary and sometimes plain stupid, is the base. The table's lines in §11 stay dry so her scenes can carry it.
- The bodies around the table's lines that Vera asked for twice: a cocoon that jerks, fingers that open, a spider that moves.
- Every read's line, each header's order, the `problem` blocks, the dawn's lines for the children, the fourth sleeper's name and record, the Godmother's record text, the six Wendford scenes, the lore line and the glossary.
- What becomes of a company that fell, and what Wendford says of the children it did not bring back.

## 13. PRs

The count is Yan's after the pass of 2026-12-13 (G0 is new, and the seventh scene and the second way add content); before it the count was twenty-two at most. Rows, sizes and prices are Yan's. No PR touches `game/`. A PR in `crates/nat20-api-contract` or `nat20-api-server` waits on nothing but its row; a PR in `crates/nat20-table` waits on the cutover (CON-55).

| PR | What it lands | Waits on |
| --- | --- | --- |
| D1 | This design with 0097, 0130, 0131, 0134, 0135, the scope's redraw, Zoya's board and Vera's reads quoted. The refinement of 0115 (the surrender condition in the header) is decision 0134, and the pack closed after a lost fight is decision 0135; both were written after the third review round (§17.8 item 9) | Stas's `/lgtm` |
| D2 | Rows (Yan) | D1 |
| C1 | core: Recharge (dice); Giant Spider with its Web on Restrained; Giant Wolf Spider | ENG-53 on `master` |
| C2 | core: monster spellcasting; Cultist; Cultist Fanatic with Hold Person, and Light and Thaumaturgy named in her list | - |
| C3 | core: forced action; Command; the Fanatic's list gains it | C2 |
| C4 | core: Spiritual Weapon as an effect with a position, cast on a bonus action; the Fanatic's list gains it (§7.2) | C2 |
| P | table: the pin, once or after each core PR | C1 to C4, full suite green |
| T1a | table: scene reads on the wire (§4, §8): contract, fixture and server for `load_scene.reads`, `scene_read` and the refusal to place a person whose read does not hold. No table-crate code | D1 |
| T1b | table: the header reader, the lines handed over with the cap, the load refusals of §4.2 rule 9 and §6 rule 13, in `crates/nat20-table` | T1a, CON-55 |
| T1c | table: reads on a drawn scene's entry, evaluated at the draw's load (§4.2 rule 13) | T1a, API-64, ENG-52, MAP-41 |
| T2 | table: `held` with `by_hand` and the death rule's exception, `arrivals`, `on_loss`, `closed_by` with `pack_closed`, `held_lost`, the dead mark (§6). Its table half drops a sleeper no read selected and sends the header's surrender condition, and waits on CON-55 | P (the web), T1a |
| T3 | table: a decision in a pack scene in a site session (0131), with `scene_loaded.decision` and `end_adventure` refused while the engine says it is open | API-64, ENG-52; CON-55 for the tool; no engine PR of its own if ENG-52 takes the goal |
| T4 | table: `certain` at an arrival (0130) | MAP-41, ENG-52 |
| T5 | table: the forced turn at the seat, the web's lines and option, line 3 before main's death line, the effect in the fight view (§7.3, §8, §11) | P (Command, Spiritual Weapon), CON-55; Vera on §11 |
| T6 | devkit: `nat20-dev play --scene`, with `--roster` | CON-55, table #715 |
| T7 | content: the slot rename, Nell's age (scope item 11) with exit row 11's test, Zoya's lore line | - |
| T8 | content: the pack `the_godmother`, its text scenes and registry records (the Godmother and the fourth sleeper among them), `closed_by`, and in the same PR the six Wendford scenes that read its deeds. §4.2 rule 9 refuses a pack whose deeds have no reader on the map, and refuses the readers without the pack, so neither can land alone | P, T1a, T1b, T2, T3, T4, T5; MAP-42; the registries; MAP-13; the narrated-spell shell of the own-hero milestone; the seeded table of §14 and the scripted fight of §6 rule 13 |
| T9 | content: `the_fair_price` with Nell's reads; the line read on `a_sleeper_did_not_wake` in Gwyn's drawn scene, and the children's slot beside it if §16 item 1 is accepted | T1c, T8, MAP-42 |
| T10 | Dina's `read_untold`, the report's counts (reads told, turns lost), the exit pair's record | T8, T9, T6 |
| G0 (new, 2026-12-13; the first step of the build) | the gate on fight 2: the chamber's geometry as a test fixture (cocoons in reach from the entrance, the Godmother at the far end, the others between) and the table of 200 seeded fights with no model (§14), one Concentration spell at a time. Stas reads the table and accepts fight 2's shape on it, or the line-up and the places change | C1 to C4, P, the server half of T2 (`held`, the warning). Gates T8, T9 and the pack's map |

Changes of 2026-12-13 to the rows above, for Yan to turn into rows. D1 merged as table #721.

- **T1a** gains the scene gate on the wire (`load_scene.gate`, `scene_gated`). **T1b** gains the table's walk to the next scene whose gate holds (§4.2 rule 14).
- **T2** gains: the third outcome (`none_free`); the warning (`held_stirs`); the surrender taken by the engine, with the header's `yielded` (decision 0134, redrawn); no dead marks after Bald Hill, and marks only for those still held under the oak (§6 rule 15); a `held` with nobody left is not sent (§6 rule 16).
- **T4** is unchanged unless §16 item 4 is answered yes; then it gains two `certain` scenes at one arrival.
- **T5**: the warning's line and the one line for a lost sleeper, in place of "line 3 before main's death line" (§11 line 3); the line for a pack closed in a world (§17.8 item 8). Vera reads them.
- **T8** gains: the seventh scene in its two files, the quiet scene, Osric at the gate, and eleven Wendford scenes where it had six (§5.2). The children's readers ride in T8, not T9 (§17.8 item 2). It waits on G0.
- **T9** keeps `the_fair_price`, with `carried_them_out` in Nell's `unless`, and Gwyn's later detail.
- **§17.8** is not redrawn (Stas, 2026-12-13): each item still open goes into the row of the PR named at its end.

That is twenty-three PRs at most.

Can start now: C2 and T7 (T7 touches nothing G0's table can change). After D1: T1a, which touches only the contract crate and the server. C1 the day ENG-53 lands. T1b, the table halves of T2 and T3, T5 and T6 wait on the cutover (CON-55, partial when last checked).

## 14. Risks

- **Most likely to sink it: the web.** If core cannot hold an attackable web, fight 2 puts no question. Cheapest test: C1's own test of "damage to the web ends Restrained", written first.
- **Cutting a child loose is never worth a turn.** If four level 3 characters bring the Godmother down inside three rounds every time, the count never starts, and moving `from_round` to 4 makes that more likely. Cheapest test: 200 seeded fights of fight 2 with no model under two scripted party policies (all on the spider; cut first), with and without surprise, with three and four sleepers, with Spiritual Weapon and Hold Person one at a time (both are Concentration), on the chamber's geometry fixture. Since 2026-12-13 this is G0, the first step of the build and a gate before the content PRs: Stas accepts fight 2's shape on its table (§13). Two signals. All on the spider saves every sleeper nine times in ten: then cutting is never the answer, and the line-up or the places change in content, never `from_round` below its floor. Cut first saves every sleeper less than half the time: then the guarantee is thin, and `from_round` goes up. `crates/nat20-duel` is the house's seeded harness; I have not checked that it can drive a scene's fight.
- **The guarantee is paid by the fight.** A company that cuts first fights eight hostiles one hand short for four rounds, and a lost fight now closes the pack. That is the cost that keeps the path from being free; the seeded table reports how often cut first loses the fight, and Stas reads that number.
- **The engine takes a surrender nobody tells.** The deed and the dawn's decision are safe now (decision 0134, redrawn). The risk left is a fight that ends with no sentence for it. Cheapest test: row N14, then T6 on scene 5.
- **The second way is the cheap way.** A company that promises nothing and rolls well brings every child out with no fight. Its price is paid outside the pack: the Godmother alive, and one Wendford scene to say so. If the exit trace shows players taking it and nothing coming back, that is a row for Zoya's board, not a rule to add here.
- **The prototype's Godmother is bigger than the block.** What the engine cannot do is telling only (§7.4). If G0's table shows a fight with no question, the answer is places and line-up first; new traits are §16 item 5.
- **Counts are the Narrator's reading.** Under 0115 nothing but the scripted fixture holds fight 1 at seven and fight 2 at eight. T6's runs on scenes 3 and 5 count the placements.
- **Command and Hold Person take the human's turns** (§7.3 rule 4 is the measure).
- **Many reads, told thinly.** §4.2 rule 7's cap is the guard; the exit trace counts reads told against reads a seat reacted to.
- **0127** (table #717, open when last checked) may move the pack's text to another repo. Nothing here depends on where the files live.

## 15. Exit rows

The scope's rows stand with their layers. Proposed refinements, for the scope's owner to take or leave. A new row carries an N-number here until Yan numbers it.

| Row | Proposed | Lowest layer |
| --- | --- | --- |
| 2, added | with the arrival in the fight, a surrender leaves no hostile creature standing, and the Fanatic's Spiritual Weapon ends with the fight | test, no model |
| 2, added | one scene 5 header counts three sleepers without `went_round` and four with it, and a `held` naming a creature not placed is refused | test, no model |
| 4a, made exact | a pack scene's decision writes its deed in a site session, and at the next contract's Wendford arrival the `certain` reader of that deed is the scene that loads | test, no model |
| 4b, 4c | on `nat20-dev play --scene` (T6) | a live run smaller than the exit run |
| 7 | falls with the pregens (Stas, 2026-12-12) | - |
| 9, made exact | forced action word by word, each built or named as left out; Spiritual Weapon clause by clause (§7.2) | core test |
| 12, the guarantee, made exact | fight 2 scripted on the exit build with four sleepers, the round-3 arrival in and Spiritual Weapon on; a level 3 party of four under the policy "two cut until no web stands, two fight; a character in a web cuts itself out first". In the committed seed the party stands at the end, no `held_lost` was logged and `all_sleepers_woke` is written; and over the 200 seeds of §14 the same policy keeps every sleeper alive in at least half | test, no model |
| N1 | on a forced turn `legal_actions` has no options, the engine plays the act, and no seat model is called | test, no model |
| N2 | in each half the stake line of fight 2 is told before the first `held_lost`, or no sleeper is lost | full run, read from the log |
| N3 | the report states, for each half, reads told against reads held, and turns each seat lost to Command and Hold Person | full run, reported, not a gate |
| N4 | a count death writes no `killed_<person>` deed and names no party member; a held person killed by a party member's rolled blow writes the `by_hand` deed with that member in `by`; the holder's death writes no deed | test, no model |
| N5 | with the dawn's decision open, `end_adventure` is refused and the decision is put; after the vote it is accepted; with no eligible choice (Nell dead) the engine says `none` and `end_adventure` is accepted with nothing put | test, no model |
| N6 | with a `soon` entry due in the zone, the `certain` reader is the scene that loads at the arrival, and the `soon` entry loads at the next draw there | test, no model |
| N7 | for each slot of §9, any two of its deeds held together make exactly one read hold | test, no model |
| N8 | a fight with no party participant standing writes its `on_loss` deed and no sleeper outcome; a new session of the pack on that world is refused with `pack_closed`; the next Wendford arrival there loads that deed's `certain` reader; and with `on_loss` in the header a won fight writes what main writes today | test, no model |
| N9, redrawn 2026-12-13 | at `held_lost` the seat prints one line, the loss line of §11 line 3, and no second line for the `life_state {dead}` that follows for that creature; both events are in the log, in that order; any other death still prints main's line; after it no seat is offered the cut on that creature's web | test, no model |
| N10 | a `held` whose `from_round` is less than its number of creatures is a load refusal | test, no model |
| N11 | a pack with no `reads` loads on a map that also holds this pack: the Mill, whose `killed_gritch` has no reader, is not refused | test, no model |
| N12 | no line of the dawn says the children's trouble is over (§5.3 layer 2) | a person: Zoya's read of the pack, Vera's read of a dawn sample |
| N14 (decision 0134) | a text scene whose header carries the surrender condition, played by a scripted Narrator that sends no `surrender`: the condition holds when its trigger does, the surrender is taken and the header's surrender deed is written; the Mill yard, with no condition in its header, plays as on main | test, no model |
| N15 (decision 0135) | after a fight with no party participant standing, the world the table saves for that session holds the loss deed, so a later session loaded from it is refused with `pack_closed` | test, no model |
| 10, redrawn 2026-12-13 | the human's handle is in the `by` of a deed written by a check he rolled himself: scene 1's check on Hesta, or the check under scene 4's promise. No vote can take that away. Goal for T3 and T8: the check under the promise is rolled by the human's character | full run, read from the log |
| N13 | on every win the children's decision is put before `end_adventure` is accepted, Nell alive or dead, and each of its deeds has a reader on the map (§16 item 1, answered yes) | test, no model |
| N16 | a scene's gate: `load_scene` of a scene whose gate does not hold is refused with `scene_gated`, and the table loads the next scene in the pack's order whose gate holds. The pack's test loads the pack under five worlds (fought and yielded; fought with no sleeper alive; `carried_them_out`; `waited_under_the_oak`; `promised_nothing` without `nell_doubts`) and asserts which scenes load, in order | test, no model |
| N17 | the second way: on a world with `promised_nothing` and `nell_doubts`, the quiet scene's first choice writes `carried_them_out`, no `start_fight` is sent under the oak, Osric's decision is put before scene 7, and scene 7's decision is put before `end_adventure` is accepted. After the second choice fight 2 starts with no `held` and no sleeper placed | test, no model |
| N18 | the warning: `held_stirs` is logged at the end of round `from_round` minus 1 with the handle of the creature that dies at the end of round `from_round` if nothing changes; every party participant has a turn between the two events; after each `held_lost`, with the holder conscious and a web still standing, it is logged again with the handle of the creature that dies next (Stas, 2026-12-13; §16 item 7); it is logged again when a named creature is cut loose before its death; every `held_lost` has before it in the log a `held_stirs` with the same handle; no player view carries a round or an order | test, no model |
| N19 | the third outcome: with every held creature dead at the win the count writes `no_sleeper_woke` and scene 7's second file loads; with one dead of several it writes `a_sleeper_did_not_wake` and the first file loads | test, no model |
| N20 (decision 0134) | with Nell alive when the Godmother falls, the engine takes the surrender and `nell_yielded` is written with no call from the Narrator; with Nell dead, the fight ends, `nell_yielded` is not written and `roots_to_the_end` is | test, no model |
| N21, the gate | G0's table of 200 seeded fights exists before T8 opens, on the geometry fixture, one Concentration spell at a time; and Stas has accepted fight 2's shape on it | test, no model, for the table; a person, Stas, for the reading |
| N22 | each deed of scene 7, `no_sleeper_woke` and `carried_them_out` has a `certain` Wendford reader, and it loads at the first Wendford arrival after its deed, together with every other `certain` reader of a deed written in that session, older first: in a world with a deed of scene 6 and a deed of scene 7 from one night, both scenes load at one arrival, Nell's first. An eligible `certain` deed of an earlier session loads at that arrival alone, and the night's readers load together at the next (§5.2 rule 3 as refined; §16 item 4, answered 2026-12-13) | test, no model |
| N23 | after a lost fight under the oak the people still held are dead in the saved world and the freed are not; after a lost fight on Bald Hill nobody is marked | test, no model |
| N24 | in a world with a loss deed, the first company's Wendford arrival loads that deed's `certain` scene; a later company's arrival scene there holds the one-line read | test, no model |
| N25 | in scene 6 the vote's rule is on the screen before the human chooses; the warning reads as a chance to act; the one loss line reads as a death | a person: Vera's read of scenes 5 to 7 at the exit |

## 16. Decisions for Stas

Everything this section held before 2026-12-12 is decided and is in the body, each with its date. Items 1 and 2 were answered by Stas on 2026-12-13 and are kept as they were put. Item 2's answer: marks under the oak for those still in the web, none after Bald Hill (§0 item 4, §6 rule 15). Items 4 to 7 were new in the pass of 2026-12-13. Stas answered items 4 and 7 on 2026-12-13 21:46Z, yes to both; they are kept as they were put, with the answer at the end of each, and are in the body. On item 5 he asked for Lev's answer («Спроси Льва»); it is written under the item and the decision is still his. Items 3 and 6 are still his.

1. **Answered 2026-12-13: yes, as a seventh scene, Breakfast (§0 item 3, §5.3).** The children at dawn: a decision in a scene of its own (§5.3). Your question needs an answer the world keeps, or it is a question the Narrator asks and nobody remembers. Proposed: the dawn is two text scenes with one decision each, Nell's under the oak and the children's at the fold gate; every win reaches the second, each choice costs something and writes a deed, and each deed is read on the road a contract later. The cost: a seventh scene where the scope says six, two votes in a row at the end of the session, choices of Zoya's for Vera to read, one slot of lines at T9; no engine work, and 0131's "one decision a scene" stands. The alternatives: a list of decisions in one scene, which costs engine work in ENG-52 and a change to 0131; or lines only, where the question is told and the answer is kept nowhere. Recommended: yes, the two scenes. What the choices are is yours and Zoya's.
2. **The children still in the web when the company falls.** Your words: the children are lost. The rule I follow until you say otherwise (§6 rule 11): at a lost fight 2 every held creature still in its web is marked dead, with no `held_lost` told; after a loss on Bald Hill nobody is marked, and the Wendford scene says what Wendford knows. The alternative is no marks, and then the people list shows the children alive in a world whose Wendford says they are lost. Recommended: the marks.
3. **Rules I follow where the rulebook is silent:** a Proposed record that was never accepted is retired, not superseded; a fallback's deed does not count toward an exit row; a working deed id may be renamed until its pack PR opens; a decision Stas made in the thread is a fact in a Proposed draft, cited with its date, and the draft stays Proposed until his `/lgtm`; a quoted read is left as it was given, old names and old numbers included; a table line changed after Vera read it goes to her again before it ships; a new exit row carries an N-number until Yan numbers it; a table line's English follows the accepted prototype where it has the words, and its Russian is a working text until Zoya sets it and Vera reads it.
4. **Two `certain` scenes from one night.** Scene 6 writes a deed about Nell and scene 7 one about the children. 0130 rule 3 loads the older at the next Wendford arrival and the other an arrival later. What the player loses: the children's answer comes back a contract late, after they have stopped waiting for it. The refinement: two `certain` entries whose deeds were written in one session both load at that arrival, older first. The cost: engine work in T4, and a visit that loads two scenes where main loads one. Recommended: yes. **Answered 2026-12-13 21:46Z: yes («Давай»).** Now in §5.2 rule 3, §5.3 rule 7 and row N22. Two things are left. The record: 0130's Status field still reads Proposed, but its own "Decided by" line makes the merge of table #721 his yes, and this page's status line says table #721 merged on 2026-12-13; so I treat 0130 as accepted and do not edit it. The refinement of its rule 3 needs a new Proposed record, which is owed and not written in this pass. And a rule I follow where the answer is silent: his yes names two scenes, and one night can write a third deed with a `certain` reader (`no_sleeper_woke`). I apply the same rule to all of them: every one loads at that arrival, older first. The cost is a Wendford arrival of three scenes in a row. A cap of two is the alternative, and it is his to say.
5. **Answered 2026-12-14 07:13Z: Stas accepts Lev's answer below («Принять ответы Льва»).** Climb Speed and Spider Climb, which are in the SRD block, are built before G0 (ENG-69) and are in the first seeded table; the thread that can be cut is not built now and is decided on G0's table; hunting the light-bearer is not built. The question as it was put: **What the prototype's Godmother does that the SRD block does not give.** None of it is built (§7.4). (a) A thread that can be cut, which grounds her: a second attackable thing on her, and a state for "out of reach". (b) The block's own Climb Speed and Spider Climb, which §7.2 leaves out: inside the block, but new work in C1. (c) A brain that goes for whoever carries the light: vision is out of scope, so nothing knows who that is. Recommended: no to (a) and (c); (b) only if G0's table shows the fight has no question with her on the floor.
   - **Lev's answer, asked by Stas 2026-12-13** (21:46Z, «Спроси Льва»). Author's read: I drew this fight, so this is advice and no evidence. It replaces the one-line recommendation above and changes it on (b). The decision is still Stas's, and until he makes it none of the three is built (§7.4).
   - **What Vera believed.** Asked whether the Godmother is a living animal or a prop, she answered: "A living animal. She chooses her ground and waits as "a knot in the dark"" (prototype, Part C, second draft, (d)). In scene 5 that ground is the roof: "She goes up her thread faster than anything falls", and then "she is back in the roof, legs drawn in, a knot in the dark, waiting". Of the three items only (b) is that.
   - **(b) Climb Speed and Spider Climb: build, and before G0.** The block (SRD 5.2.1, Giant Spider): "**Speed** 30 ft., Climb 30 ft." and "**_Spider Climb._** The spider can climb difficult surfaces, including along ceilings, without needing to make an ability check." The question it puts to the player: she is out of your blade's reach this turn and a child dies at the end of round 4, so what does your sword do now: cut a web, hold the others off the ones who cut, or stand where she must come down? Without it a blade's turn has one best answer, walk and swing, and that is a corridor. By the SRD she also provokes an Opportunity Attack each time she goes up, since her two traits, Spider Climb and Web Walker, give her no free way out of a reach; I have not checked that the engine has that Reaction. The cost: core work I have not sized (movement on a wall and a ceiling, a roof with a height in the geometry fixture, two moves in her scripted brain: up after a bite, down to bite); a harder fight for a company of blades, in a pack that a lost fight closes; and the company does not climb after her, because nothing here builds climbing for characters. No rule outside the block. Nothing is added to the creature: a line of her own block that §7.2 leaves out is put back, and building it is still his yes. The fight without it: a 26 HP animal standing at the far wall. By my arithmetic from memory of level 3 numbers, which is not a count, two spells and one charge bring her down in round 2, and the count from round 4 starts only if the seven others hold the company off. And the Narrator cannot say "roof" on any turn a sword lands on her (the table above), so the sentence Vera believed is one the engine makes false. Would Vera get through the fight alone without it: yes. Would she still say "a living animal": I do not know, and her read at the exit says.
   - **(a) The thread that can be cut: do not build now; decide on G0's table.** The question it would put: one attack, on her thread to bring her into everyone's reach, or on a child's web. It is the prototype's best line in the fight, "for the first time tonight she is somewhere she did not choose", and the one a player would retell. The cost: a second attackable thing on her, with an AC and hit points no block gives; a state "grounded" that her own Climb Speed ends on her next turn unless a second new rule says otherwise; a rule outside the SRD on a creature, which is his standing rule that nothing is added to a creature without his yes; core work for an object tied to a creature; one more public line and its rows in the visibility table. The fight without it, with (b) in: the ways to her are a ranged attack, a blow when she comes down, and the Opportunity Attack as she goes up; the thread is the Narrator's telling only, where no engine state says otherwise. Build it later only if G0's table, with (b) in, shows blades with no blow on her for most of a fight.
   - **(c) Going for whoever carries the light: do not build.** The question it would put is a good one, who carries the lamp, and it is asked before the fight. But vision and light are out of scope, her block gives her Darkvision 60 ft., and nothing in the engine knows who carries a light. The player would also have to be told the rule before choosing; untold, it is a target picked for a reason nobody at the table can read. The cost: a fact about who holds the light, a rule in her brain that reads it, and a told line, all three new. The fight without it: her brain picks its target by its script, and the lamp is the Narrator's telling.
   - **G0 (ENG-67).** Both signals of §14 are made of how fast she falls, and reach decides that. So (b) is in the first seeded table, or that table measures a fight we will not ship and its 200 seeds are run twice: the fixture has the roof, her brain uses it, and the table's header names her target policy, any fixed one. If the climb cannot land before G0, the honest other choice is no roof at all, in the telling too, and G0 gates that fight. (a) and (c) wait for the table's result. The cost of this answer: G0, the first step of the build, waits on one piece of core work. How that piece is split out and what it costs is Yan's.
6. **Answered in part, 2026-12-14 07:13Z (Stas, «второе»).** The way with no fight stays. If the company waits under the oak for the Godmother, Nell does not stand with the company: she is against it, as fight 2's header has her, and the fight can write `nell_yielded`. Still open, for Zoya's pack text and not for the engine: who else is in the quiet chamber, and whether Nell is ever back at the well after she walks east. The question as it was put: **Story the second way needs, for you and Zoya.** Who is in the quiet chamber besides Nell and the children. Where Nell stands if the company waits for the Godmother: against it, as the header has her, or beside it, which is a person of `here` on the party's side and a fight that cannot write `nell_yielded`. Whether she is ever back at the well after she walks east. I draft none of it. Until it is answered, the fight after the wait is scene 5 as written, without the children.
7. **A warning before each later death.** Decided: one before the first. The same event could name the next child after each loss, with no new field. Without it the second death comes with no chance given, and that is where Vera became a passenger on her third read (§17.7). Recommended: yes. **Answered 2026-12-13 21:46Z: yes.** Now in §6 rule 14, §8, §11 line 3 and row N18. The same sentence of §11 line 3 is now printed once for each child; that repeated use goes to Vera before T5 ships (item 3's rule on a changed table line), and a second wording, if she asks for one, is Zoya's.

## 17. Zoya and Vera on this redraw

Both read it on 2026-12-12 (decision 0069): Zoya the board of `wend` with the redraw, 0097, 0130 and 0131 among her files; Vera the Russian lines of §11 alone, with names in place of the blanks, twice. Their pages of 2026-11-24, the five review findings against that draft, and the two review rounds of 2026-12-12 as the reviews wrote them, are in `git log -- docs/design/the-godmother-system-design.md` (table #492, table #721).

Would Vera get through this alone? On the lines she read: yes, both times, the second time less easily. Lines 2 and 6 failed her second read as worded and are rewritten in §11; line 3 now has main's death line after it. She read all three a third time: §17.7.

§17.2, §17.3 and §17.5 are quoted as they were given and are not edited. Where a quote names a section, a line or a §16 item, it means the draft it was written on; where it says Арахта it means the name Thrum replaced on 2026-12-12; and §17.5's own introduction was written before this pass, so where it says a point is open, §17.1 says where it went.

### 17.1 Each finding or point, and where it is answered

Nothing in this table is open except Vera's third read and the row marked Open.

| Finding or point | From | Answered where |
| --- | --- | --- |
| The November pages and the five findings against that draft | Zoya, Vera, review, 2026-11-24 | the redraw: 0130 rule 2, §3 question 4, §5.1 rule 2, §9, §4.2 rule 9 |
| The cocoon: "This is death" is a verdict; no fact withheld; the death is on screen already | Vera, Zoya, second review finding 1 | said at once, by the table's line and then main's own (Stas, 2026-12-12): §6 rule 3, §11 line 3, 0097, row N9 |
| Line 2: whose act; «Вырубить» heard as "knock out" | Vera, both reads | §11 line 2, rewritten; unread |
| Lines 1 and 6, Russian; line 6 names the caster; «Этот ход отнимает» made her a passenger | Zoya; Vera's second read | line 1 holds; §11 line 6 rewritten, §7.3 rule 2; unread |
| Command on the human, on four conditions; the shield on a strap | Zoya, Vera | §7.3 rules 5 and 6, the goal for C3 (Stas, 2026-12-12) |
| A lost fight cannot be struck; a loss deed inside `on_end` closes the pack | Zoya; second review finding 3 | the loss deed, in `on_loss`, and the pack closed by choice (Stas, 2026-12-12): §6 rule 11, §8, §9, §10, row N8 |
| One-slot reads do not exclude each other | Zoya | §4.2 rule 11, §4.4, §9, row N7 |
| The gate of `the_fair_price`; the promise as a person read; a reader for `killed_hesta` | Zoya | §3 question 9; §9 and §4.2 rule 12; §2 and §9 |
| The fourth sleeper and the neighbour have no record | Zoya | the child is named and recorded, the neighbour stays an unnamed Cultist (Stas, 2026-12-12): §6 rule 9, §9 |
| The barrow-lights deeds | Zoya | a later quest (Stas, 2026-12-12): §9 |
| Is The Way Back on the Chapter 1 road? | Zoya, for Yan | yes, before this pack (Stas, 2026-12-12): §9 |
| A dead sleeper is only absent on the next contract | Zoya | §9: a line read in Gwyn's drawn scene, at T9 |
| The death rule names a party member for a count death, and gives the Godmother a deed | first review, finding 1 | §6 rule 10, `by_hand`, row N4 (Stas, 2026-12-12) |
| The dawn decision can be skipped; a dawn with Nell dead stalls `end_adventure` | first review, finding 2; second review, finding 2 | §5.1 rules 2 and 3, `scene_loaded.decision` in §8, row N5, 0131 |
| The wire cannot carry rule 4's refusal | first review, finding 3 | §8: a read's `here` rides on the wire |
| The fourth sleeper and the `held` list | first review, finding 4 | §6 rule 9, §8, §10 |
| T8 cannot load before T9 | first review, finding 5 | §13: the Wendford readers ride in T8 |
| Reads for a drawn scene | first review, finding 6 (Copilot) | §4.2 rule 13, §8, T1c |
| `certain` against `soon`; "can start now: T1"; scope row 11's stem "eight" | first review, smaller three | §5.2 rule 1 and row N6 (Stas, 2026-12-12); T1 split in three; fixed in the scope by the calling thread |
| §4.2 rule 9 states the death rule narrower than main | second review, finding 4 | §4.2 rule 9, rewritten: it binds packs that carry reads, and says what main writes beyond it; row N11 |
| Who Nell is, how a body shakes off a word, that no spider moves, the cocoon that jerks | Vera, both reads | not mechanisms: scene text and the Narrator's, Zoya's (§12) |
| The stress in the name, the glossary, the lore line | Zoya | hers, at T7; the stress falls away with the one-syllable name |
| Vera's third read of §11 lines 2, 3 and 6 | §17.7 | lines 2 and 6 pass; the pair of death lines is open as seat text for T5 and is decision 0097's "revisit when" signal, named in §17.8 |
| Open: the children at dawn, and the children in the web at a loss | Stas, 2026-12-12 | §16 items 1 and 2 |
| A record for the refinement of 0115, and one for the closed pack | Stas's "ok" and «след и закрыт», 2026-12-12; third review, item 9 | decisions 0134 and 0135, both Proposed |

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

### 17.5 Vera's second read, on the lines after the answer pass (2026-12-12)

She read §11's rewritten lines alone: line 1, both options of line 2, line 3, and lines 4, 6 and 7 with «Брось». Lev has not answered this page.

Would Vera get through this alone? Yes, but less easily than on the first read. Two rewrites made a line worse, and they go back before the content PR:

- **Line 2, «Вырубить из паутины: {Имя}».** She heard "knock out" and for a moment thought Maren was to be struck. The word needs to free, not to fell: for instance «Высвободить из паутины: {Имя}».
- **Line 6, «Этот ход отнимает {Кто}».** Naming the caster this way reads as "the turn is now Nell's", and here she became a passenger for the first time. Zoya's condition (the miss belongs to the one who stopped it) stands; the wording does not carry it yet.
- **Line 3 without the verdict** works as fear ("I was afraid he had died") and leaves her asking what she can do. That is the question §16 item 16 puts to Stas.
- Her last section asks for bodies: a cocoon that jerks, fingers that open. Those are the Narrator's sentences around these lines, and go to Zoya with the scene text.

> 1. Что я поняла
> Марен попала в паутину. Её можно разрубить: она сама может это сделать, или кто-то рядом. Я бы нажала «Вырубить из паутины: Марен» за любого, кто стоит близко, или «Разрубить паутину на себе» за саму Марен. Потом Тэм в коконе затих, и я испугалась, что он умер или задыхается. Потом Нелл одним словом заставила Брена бросить оружие. Брен его уронил, а на следующем ходу я бы подняла меч.
>
> 2. Что я бы переспросила вслух
> - «бить труднее, уклоняться тоже»: это значит, что ей теперь труднее попасть по врагу и труднее увернуться самой? «Уклоняться тоже [труднее]» я поняла только со второго раза.
> - «изнутри самой или снаружи любому, кто дотянется»: «дотянется» значит «стоит рядом»? Или это про длину оружия?
> - «Вырубить из паутины» рядом с «Разрубить паутину»: это одно и то же действие? «Вырубить» по-русски скорее «оглушить» или «вырубить лес», и на миг я подумала, что Марен надо ударить.
> - «Тэм в коконе больше не шевелится.»: он умер, без сознания или просто затих? Что мне теперь делать, тоже не сказано. Когда он попал в кокон? Это первое упоминание, и я решила, что что-то пропустила.
> - «Стряхнуть его не вышло»: кому не вышло? Брену? Значит, он пытался сопротивляться, и какой-то бросок не удался?
> - «Этот ход отнимает Нелл»: то есть ход Брена теперь у Нелл? Кто нажимает кнопку, я или игра? Здесь я не поняла, чей это был ход.
>
> 3. Где я стала пассажиром
> На «Этот ход отнимает Нелл». Ход у меня забрали, и я просто смотрела. Это ещё терпимо, потому что сказано, что дальше Брен снова ходит сам. Закрывать ноутбук я бы не стала.
>
> 4. Где стало скучно
> Скучно не было, всё коротко. Строку про паутину я перечитала дважды, у неё рубленый ритм: «с места не сойти, бить труднее, уклоняться тоже». Слово «Брось» прозвучало дважды, сначала у Нелл, потом в напоминании, и во второй раз это уже лишнее. Улыбнуться было не над чем.
>
> 5. Где я не поверила
> - «Тэм в коконе больше не шевелится.»: человек в паутине бьётся, хрипит, кокон дёргается. Здесь он просто перестал шевелиться, и никто рядом этого не заметил, никто не вскрикнул. Пауки тоже ничего не делают. Тело исчезло из сцены.
> - «Нелл говорит Брену одно слово: «Брось».»: я не вижу, как Брен это слышит. Пальцы разжимаются против воли? Он смотрит на свои руки? Сразу идёт отчёт: «подчинится, один раз». Это правило, а не человек.
> - «Брен роняет всё, что в руках.»: «всё» звучит как вещи из сумки. Посреди боя я бы увидела, как меч звякает о камень и Брен застывает от ужаса. Тела нет, есть только опись.

### 17.7 Vera's third read, after Stas's answers were folded in (2026-12-12)

She read §11 lines 1, 2, 3, 4, 6 and 7 alone, as they stand now. Lev has not answered this page; nothing in it reopens a decision.

Would Vera get through this alone? Yes. The two lines that failed her second read pass: «Высвободить из паутины» is clear, and of the taken turn she says "this is honest, it was explained to me, and I do not mind, since it is once". What is left is wording for the content PR, where every changed line goes to her again:

- **Line 3 with main's «{Имя} гибнет.» under it** reads as "a body, then a certificate": the second line kills the first. Stas decided the death is said at once; how the two lines sit together (one line, or the Narrator's sentence between them) is seat text for T5.
- **She became a passenger at the child's death**: read alone, it comes with no chance given. In play §6 rule 8 has the scene say when the fight opens that the children are going; that line carries the whole warning, so it is the one line of scene 5 that must not be cut, and it goes to her with the scene.
- **Line 6:** «говорит» in the present reads as the word being said again, and «то, что держит в руках» loses the sword she is then offered to pick up. Name the thing that fell.

> 1. Что я поняла
> Марен попала в паутину. Ей самой нельзя сойти с места, бить и уклоняться ей тоже труднее. Выбраться можно двумя способами: прорубиться изнутри или попросить кого-то рядом разрезать паутину снаружи. У неё есть кнопка «Разрубить паутину на себе», у остальных есть «Высвободить из паутины: Марен». Я бы сначала попросила кого-то из товарищей освободить её, чтобы она не тратила свой ход. Дальше Тэм погибает в коконе. Потом некая Нелл приказывает Брену одно слово, он один ход ему подчиняется и роняет оружие, а на следующем ходу может его поднять. Я бы подняла меч.
>
> 2. Что я бы переспросила вслух
> - «бить труднее, уклоняться тоже»: насколько труднее? Это в цифрах где-то видно или мне просто поверить на слово?
> - «любому, кто дотянется»: кто именно дотягивается? Мне это покажут, или я должна сама помнить, кто где стоит?
> - «Стряхнуть его не вышло»: стряхнуть что, слово? Значит, была попытка, и она не удалась, но я её не делала. Кто бросал кости, я или машина за меня? Вот это я бы спросила.
> - «Тэм в коконе»: когда Тэм оказался в коконе? Паутину Марен мне показали, а кокон Тэма появляется уже готовым. Пропустила я что-то или мне это не показали?
> - «Нелл»: кто она? Враг? Наша? Говорит по-нашему?
>
> 3. Где я стала пассажиром
> Ход Брена: «В этот ход выбирать нечего». Это честно, мне это объяснили, и я не возражаю, раз это один раз. А вот смерть Тэма меня пассажиром сделала. Он погиб между двумя строчками, и я не помню, чтобы мне давали шанс его спасти. Ноутбук я бы не закрыла, но тут почувствовала, что всё произошло без меня.
>
> 4. Где стало скучно
> Скучно не было, всё коротко. Дважды я перечитала «Разрубить её можно изнутри самой или снаружи любому, кто дотянется»: «самой» и «любому» стоят криво, сначала не поняла, кому «самой». Ничего не вызвало улыбку.
>
> 5. Где я не поверила
> - «Тэм в коконе больше не шевелится.» / «Тэм гибнет.»: две строки подряд говорят одно и то же, и вторая убивает первую. Первая страшная, как у Кинга: неподвижный кокон, и ты сама догадываешься. Вторая звучит как протокол. Я как переводчик слышу повтор: сначала тело, потом справка.
> - «Брен роняет то, что держит в руках: так велит слово, которое говорит Нелл»: слово было произнесено в прошлый ход, а здесь «говорит» в настоящем времени, будто она повторяет его. И «то, что держит в руках» хотя потом выясняется, что это меч. Человек роняет меч, а не «то, что держит». Я представила себе вещь без названия, а через ход оказалось, что это меч, и картинка сломалась.
> - «Нелл говорит Брену одно слово: «Брось»»: кавычки в кавычках, на экране это глаз спотыкает. Тут дело не в жесте, а в слухе.
> Больше ни одно движение меня из истории не выбило. Да и движений тут почти нет, Марен в паутине даже не дёргается.

### 17.8 Third review round, on the pass that folded Stas's answers (open)

`/code-review high` on that pass. Corrected in the commit that adds this section: the scope's exit rows 12 and 13 now sit below row 11, so the rendered numbers match; the status of Vera's third read. The rest is open. None of it reopens a decision of Stas's; each is a rule the named PR has to settle, and the calling thread's recommendation is to carry them into those PRs' rows rather than redraw this page a fourth time, since three rounds have each found as many new points as they closed.

1. **§4.2 rule 9 and older packs, again.** Once T9 puts reads on `the_fair_price`, The Way Back becomes "a pack that carries reads" and its unread deeds refuse its load. Bind the rule to deeds written by a header that itself carries reads. (T1)
2. **T8 and T9 if the children's decision is accepted** (§16 item 1): its deeds' only reader is in T9. Move that slot into T8. (T8)
3. **Exit row 10. Settled (Stas, 2026-12-13: «Его собственная проверка»).** The human's trace is a check he rolls himself: his handle in the `by` of a deed that a typed check wrote on his own roll, scene 1's check on Hesta or the check under scene 4's promise. A vote can take a voted deed's `by` from him; it cannot take a roll. For the build: the check under the promise is rolled by the human's character. (T3, T8; §15 row 10, redrawn)
4. **The pair of death lines** (§11 line 3 and main's «{Имя} гибнет.»): Vera reads "a body, then a certificate", and became a passenger at the death when the lines stood alone. Decision 0097 names this as its signal to come back. Stas's decision that the death is said at once stands; what is open is how the seat says it and that the opening warning of scene 5 must survive. (T5, Zoya)
5. **Loss readers and the next company. Settled (Stas, 2026-12-13: «Каждая, коротко»).** The first company after a fall hears in full why the oak is closed: the loss deed's `certain` scene, once. Every later company hears one line: a line read on the loss deed in a Wendford arrival scene that is not `once` (§9). The world does not forget. A party that kills Nell and then falls holds two `certain` deeds, and 0130 rule 3 orders them, older first. (T8, T9; row N24)
6. **The dawn's open-or-not is told once, at load.** If the captive dies inside the scene the table refuses `end_adventure` on a stale "open". Let the table ask again before it refuses. (T3)
7. **The arithmetic behind `from_round` 4** leaves out what slows cutting: ~~the web's damage immunities~~ (withdrawn 2026-12-13: the Giant Spider's web is immune only to Poison and Psychic, §0), Disadvantage for a Restrained cutter, Hold Person lasting several turns. Redo the sum when C1 quotes the SRD block, and name who cuts in row 12's policy. Stas's guarantee is the constraint; the round is the variable. (C1, row 12)
8. **A closed pack needs a line.** The mechanism is a refusal (`pack_closed`), so a player who walks to the oak needs words for it, read by Vera; and something must save the world after a lost fight, or an old save reopens the pack. (T5, T8)
9. **Two changes still owe a record** (Rule 8): the surrender condition in the scene header (a refinement of 0115) and the pack closed after a lost fight. Both are Stas's decisions of 2026-12-12 and need a Proposed record each before this PR can be green. Answered: decision 0134 (the surrender condition in a scene header) and decision 0135 (a lost fight closes the pack), both Proposed, in this PR.
10. Smaller: C2 names Light and Thaumaturgy while core refuses an empty-payload spell today, with no PR named for adding them after the shell; `docs/roadmap.md` does not yet say The Way Back is on the Chapter 1 road or that this pack waits on the shell (Yan's page); after a loss on Bald Hill nobody is marked dead while the scope says the children are lost (§16 item 2).
11. **From the review of the two records** (0134, 0135). Corrected in them: option C's cost in 0134 (one proof file, not the Mill), where the recommendation was made, API-67 cited. Open: main's text header has no `yielded` list, so with Nell dead another cultist's surrender would still write `nell_yielded` (0134 open item 5; T2); the closed pack has not been read by Vera (0135 open item 5; T8); rows N14 and N15 are new.

## Sources

- `docs/scope/the-godmother-scope.md` as redrawn 2026-12-12; `docs/roadmap.md` (Order now, SRD tier 1); `tasks/srd-bestiary/ENG-53.md`; `tasks/cards-become-scenes/` (API-64, API-65, ENG-52, MAP-41, MAP-42, MAP-45).
- Stas's decisions of 2026-12-12, 17:28Z and 17:53Z, and his question and definition of 17:48Z, in the pack's thread (table #721).
- `docs/design/text-scenes-design.md`; `docs/design/cards-become-scenes-design.md` §3, §6, §8, §11; `docs/design/rust-table-design.md`; `docs/design/creation-and-prologue-design.md`.
- Decisions 0043, 0057, 0062, 0069, 0070, 0075, 0080, 0083, 0109, 0110, 0115, 0119, 0124; Proposed 0097, 0130, 0131, 0134, 0135; retired 0095, 0096.
- `crates/nat20-api-contract/src/scene.rs` (`EndWhen`), `envelope.rs` (`StartFight`); `crates/nat20-world/src/deck.rs` (the `soon` queue); `crates/nat20-table/src/pack/`, `seat_lines.rs` (the death line); `crates/nat20-devkit/src/main.rs`; `scenarios/the_silent_mill/scenes/s3_mill_yard.md`; `worlds/wend/map.json`, `npcs.json`, `deck/wendford.json`.
- The fork at 8e7a26e: `assets/registries/` (monsters, conditions, spells), `core/src/components/resource.rs`.
