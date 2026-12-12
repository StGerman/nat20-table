# 0097. A held creature is lost by the round, while its holder stands, and a lost one is dead

- **Status:** Proposed
- **Date:** 2026-11-23; edited 2026-12-12 for the design's redraw (Restrained is ENG-53's; a scene is text, decision 0115; a lost creature is dead)
- **Decided by:** Lev Neiman proposes option C in `docs/design/the-godmother-system-design.md` §6. Stas decides; the merge is his yes.

## Context

The scope wants sleepers the engine can count: one the party did not reach in time does not wake, and the count writes a deed at the fight's end (`docs/scope/the-godmother-scope.md` §2 item 4, §6 questions 3 and 16). One constraint: a fight that ends early by surrender never costs a child nobody had a turn to reach. Facts, checked on main 5cecc6a and fork `master` 8e7a26e:

- The Giant Spider's Web holds a creature Restrained until the web is destroyed (SRD 5.2.1, from memory; the block is in neither repo). Core has no Giant Spider, no web and no Restrained yet: Restrained is ENG-53, and the web is the Godmother's own core work. Whatever frees a webbed party member in fight 1 has to be built for the stat block anyway.
- A scene is one text file the Narrator stands (0115). The Narrator places the creatures and sends a fight's terms; what the engine must hold travels from the scene's header through the table with `start_fight`, as `on_end` does (API-65, done).
- A neutral creature in no initiative takes no turn and is attacked by no scripted monster.
- The engine never calls a surrender on its own; the Narrator does, while the condition holds.
- Vera, given the November line for a lost sleeper, asked whether the child was dead and whether she could still save him. Zoya's board: a child who "does not wake" while the engine records no death leaves a fact withheld, and the people list shows her alive on the next contract.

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
- Pro: the constraint holds by construction, whatever surrender terms the Narrator sends: nobody dies at a fight's end, only at a round's, and never before every character has had three turns.
- Pro: no model in it: the block comes from the header, and the engine stops the count when the spider falls.
- Pro: the loss is a death the engine records, so the table's line, the dawn and the next contract's people list all say the same thing.
- Con: one block on `start_fight` and one event. If the party can kill the spider inside the first rounds every time, cutting is never worth an action; only a table of seeded fights can show that.

### D. The spider attacks the sleepers
- Pro: the loss is a death by an attack the engine already resolves.
- Con: the scripted policy would have to target neutral creatures, and a child dies by a bite on screen every time.

## Decision

Proposed: C. It is the one where the player can read the system during the fight and the record does not depend on the model.

## Consequences

- Contract, additive (design §8): `start_fight.held {holder, creatures, from_round, all_free, not_all, by_hand}`, sent by the table from the scene's header; the DM's fight view gains who is next and at which round's end; the public event `held_lost {handle}`.
- Holder and held are people of the scene's `here`, so their handles are their ids. The Godmother gets a registry record for that reason (design §7.4).
- From Initiative each held creature is Restrained in a web of the holder's, with no save. "Cut loose" is the stat block's own rule: one attack against that web, the same act that frees a webbed friend in fight 1.
- A lost creature dies through core's own damage path, as a hazard's damage does, and the person is marked dead in the world's people. The engine adds no rule on a creature (Rule 5). A later scene does not place a dead person of `here` (0115's guard), which is how the dawn knows whose child it was: no deed for each held creature is needed, and the November draft's are cut.
- The round the count starts from is header data, DM only. The proposal is 3; a seeded table of fight 2 under two scripted party policies sets it before the pack merges (design §14).
- At the party's win the engine writes `a_sleeper_did_not_wake` if any held creature is dead, else `all_sleepers_woke`. A fight the party loses writes neither; what it does write is the design's §6 rule 11.
- Added on 2026-12-12, on a review finding: the people of the block, the holder and the held, are outside the death rule. Main's rule (`follow_blows`, `crates/nat20-api-server/src/session/cards.rs`) writes `killed_<person>` by whoever rolled the damage or, with no roll, by whoever acted last; the count's damage has no roll, so it would name a party member for a death the web caused. A count death writes no deed. A held creature killed by a blow a party member rolled writes the block's third deed, `by_hand`, with that member in `by`. The holder's death writes none (design §6 rule 10, §16 items 17 and 18). The block on the wire is `held {holder, creatures, from_round, all_free, not_all, by_hand}`.
- Added on 2026-12-12, on a review finding: a held creature that a scene's read selects is in the block only when the read holds. The table drops the others before `start_fight`, and the engine refuses a block that names a creature not placed (design §6 rule 9). That is how one header counts three sleepers or four.
- The table's line for `held_lost` said it is a death and that cutting is too late. Vera stopped believing at that line on 2026-12-12, which is this record's own signal under "Revisit when". Proposed now: the line says only that the creature has stopped moving, the seat stops offering the cut on that web, the engine's record is dead from that round's end, and the death is said at dawn (design §11 line 3, §6 rule 12, §16 item 16). Vera reads the new line (scope exit row 5, decision 0070).

## Revisit when

- The seeded table shows one policy saving every sleeper in nine fights of ten: then the round, the order or the line-up, in content.
- Vera or a player stops at the line that tells a sleeper is dead (decision 0070's own signal).
- Core cannot hold a web that can be attacked: then cutting loose has no carrier and the design comes back.

## Sources

- `docs/design/the-godmother-system-design.md` §3 questions 3 and 16, §6, §8; decisions 0070, 0115.
- `crates/nat20-api-contract/src/envelope.rs` (`StartFight`), `scene.rs` (`SurrenderCondition`, `EndRule`); `tasks/srd-bestiary/ENG-53.md`.
- Zoya's board and Vera's read of 2026-11-24, in `git log -- docs/design/the-godmother-system-design.md`.
