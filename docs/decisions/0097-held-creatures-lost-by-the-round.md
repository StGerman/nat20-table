# 0097. A held creature is lost by the round, while its holder stands, and a lost one is dead

- **Status:** Proposed
- **Date:** 2026-11-23; edited 2026-12-12 for the design's redraw (Restrained is ENG-53's; a scene is text, decision 0115; a lost creature is dead), and again the same day for Stas's decisions (the death is said at once; the guarantee; the count starts at round 4)
- **Decided by:** Lev Neiman proposes option C in `docs/design/the-godmother-system-design.md` §6. Stas answered "ok" on 2026-12-12 17:53Z in the pack's thread (table #721), with one condition, in his words: «должен быть шанс пройти без гибели спящих» (there must be a chance to get through with no sleeper dead). The record stands only with that guarantee, and stays Proposed until the merge, which is his yes.

## Context

The scope wants sleepers the engine can count: one the party did not reach in time does not wake, and the count writes a deed at the fight's end (`docs/scope/the-godmother-scope.md` §2 item 4, §6 questions 3 and 16). One constraint: a fight that ends early by surrender never costs a child nobody had a turn to reach. One guarantee, from Stas on 2026-12-12: a path with every sleeper alive exists for a level 3 party of four that also fights, and a test with no model shows it. Facts, checked on main 5cecc6a and fork `master` 8e7a26e:

- The Giant Spider's Web holds a creature Restrained until the web is destroyed (SRD 5.2.1, from memory; the block is in neither repo). Core has no Giant Spider, no web and no Restrained yet: Restrained is ENG-53, and the web is the Godmother's own core work. Whatever frees a webbed party member in fight 1 has to be built for the stat block anyway.
- A scene is one text file the Narrator stands (0115). The Narrator places the creatures and sends a fight's terms; what the engine must hold travels from the scene's header through the table with `start_fight`, as `on_end` does (API-65, done).
- A neutral creature in no initiative takes no turn and is attacked by no scripted monster.
- The engine never calls a surrender on its own; the Narrator does, while the condition holds.
- Vera, given the November line for a lost sleeper, asked whether the child was dead and whether she could still save him. Zoya's board: a child who "does not wake" while the engine records no death leaves a fact withheld, and the people list shows her alive on the next contract.
- A death through core's damage path logs a public `life_state {dead}`, and the seat prints «{Имя} гибнет.» for it (`crates/nat20-table/src/seat_lines.rs`). A count death is on screen the moment it happens, whatever a design says.

## Options

### A. Still in a cocoon when the fight ends (the concept)
- Pro: one check, at the end.
- Con: winning becomes the moment of loss. A party learns to leave one weak enemy alive and cut at leisure, and a quick surrender costs children nobody reached, which the scope forbids.

### B. A round deadline for all sleepers
- Pro: simple to say.
- Con: all or nothing in one round; and the clock runs on after the spider is dead, so only the Narrator's call of the surrender stops it.

### C. One a round, from a stated round, while the holder is up (proposed)
From the end of a round the scene's header names, and at the end of each round after it, the next held creature still in its web dies, in the header's order, as long as the creature that holds them is conscious. A creature whose web is destroyed is safe. When the holder is down the count stops for good.
- Pro: both ways the concept names are ways to beat the same clock: cut a child loose, or bring the spider down. Neither is free: an action spent on a web is not spent on the fight.
- Pro: the constraint holds by construction, whatever the surrender terms: nobody dies at a fight's end, only at a round's, and never before every character has had the header's number of turns.
- Pro: no model in it: the block comes from the header, and the engine stops the count when the spider falls.
- Pro: the loss is a death the engine records, so the table's line, the dawn and the next contract's people list all say the same thing.
- Con: one block on `start_fight` and one event. If the party can kill the spider inside the first rounds every time, cutting is never worth an action; only a table of seeded fights can show that.

### D. The spider attacks the sleepers
- Pro: the loss is a death by an attack the engine already resolves.
- Con: the scripted policy would have to target neutral creatures, and a child dies by a bite on screen every time.

## Decision

Proposed: C, with the guarantee below. It is the one where the player can read the system during the fight and the record does not depend on the model.

## Consequences

- Contract, additive (design §8): `start_fight.held {holder, creatures, from_round, all_free, not_all, by_hand}`, sent by the table from the scene's header; the DM's fight view gains who is next and at which round's end; the public event `held_lost {handle}`.
- Holder and held are people of the scene's `here`, so their handles are their ids. The Godmother has a registry record for that reason (design §7.4; Stas, 2026-12-12).
- From Initiative each held creature is Restrained in a web of the holder's, with no save. "Cut loose" is the stat block's own rule: one attack against that web, the same act that frees a webbed friend in fight 1.
- A lost creature dies through core's own damage path, as a hazard's damage does, and the person is marked dead in the world's people. The engine adds no rule on a creature (Rule 5). A later scene does not place a dead person of `here` (0115's guard), which is how the dawn knows whose child it was: no deed for each held creature is needed, and the November draft's are cut.
- The death is said at once, in the fight (Stas, 2026-12-12). The seat prints the table's line for `held_lost`, "{Name} has stopped moving inside the web.", and then main's own death line, unchanged, as for any death. No player view is changed and nothing is kept until dawn. The proposal of the answer pass, to say only what the company sees and name the death at dawn, is dropped: the death was on screen already. From `held_lost` the seat no longer offers the cut on that web (design §6 rules 3 and 12, §11 line 3).
- The guarantee (Stas, 2026-12-12), as two checks (design §6 rule 13). First: `from_round` is never less than the number of held creatures the header can send, and a smaller one is a load refusal. Second: fight 2 scripted with no model on the exit build, four sleepers, a level 3 party of four of whom two cut and two fight, ends with the party standing and every sleeper alive, and holds that in at least half of the seeded table's fights.
- The arithmetic (design §6, with every stat-block number from memory until the core PR quotes it). No sleeper dies only if every web is destroyed, or the holder is down, before the end of round `from_round`. A web has Armor Class 10 and 5 Hit Points: about 0.7 a try for a level 3 character, so two actions a web. Four sleepers: 8 actions. A party of four has 4 actions a round, and fight 2's hostiles can take about four of them in the first rounds. At round 3: 12, less 8, less 4, leaves none to fight with. At round 4: 16, less 8, less 4, leaves 4. So the round is 4, where this record said 3 before; header data, DM only. The seeded table of fight 2 (design §14) may raise it or change the line-up, and may not lower it under the first check.
- At the party's win the engine writes `a_sleeper_did_not_wake` if any held creature is dead, else `all_sleepers_woke`. A fight the party loses writes neither: it writes its loss deed from the header's `on_loss`, and the pack is closed in that world (design §6 rule 11; Stas, 2026-12-12). So no rule here serves a sleeper who is already dead when the scene loads.
- The people of the block, the holder and the held, are outside the death rule (Stas, 2026-12-12). Main's rule (`follow_blows`, `crates/nat20-api-server/src/session/cards.rs`) writes `killed_<person>` by whoever rolled the damage or, with no roll, by whoever acted last; the count's damage has no roll, so it would name a party member for a death the web caused. A count death writes no deed. A held creature killed by a blow a party member rolled writes the block's third deed, `by_hand`, with that member in `by`. The holder's death writes none (design §6 rule 10).
- A held creature that a scene's read selects is in the block only when the read holds. The table drops the others before `start_fight`, and the engine refuses a block that names a creature not placed (design §6 rule 9). That is how one header counts three sleepers or four. The fourth has a name and a registry record (Stas, 2026-12-12).

## Revisit when

- The seeded table shows the policy "all on the spider" saving every sleeper in nine fights of ten: then the line-up or the places, in content.
- The seeded table shows the policy "cut first" saving every sleeper in fewer than half: then `from_round` goes up.
- Vera or a player stops at the lines that tell a sleeper is dead (decision 0070's own signal).
- Core cannot hold a web that can be attacked: then cutting loose has no carrier and the design comes back.

## Sources

- `docs/design/the-godmother-system-design.md` §3 questions 3 and 16, §6, §8, §11, §14; decisions 0070, 0115.
- Stas's decisions of 2026-12-12, 17:53Z, in the pack's thread (table #721).
- `crates/nat20-api-contract/src/envelope.rs` (`StartFight`), `scene.rs` (`SurrenderCondition`, `EndRule`); `crates/nat20-table/src/seat_lines.rs`; `tasks/srd-bestiary/ENG-53.md`.
- Zoya's board and Vera's read of 2026-11-24, in `git log -- docs/design/the-godmother-system-design.md`.
