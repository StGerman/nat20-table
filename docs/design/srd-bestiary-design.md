# SRD bestiary («Бестиарий SRD»): system design

Status: Proposed. Lev Neiman, 2026-12-12, branch `table/srd-bestiary-scope-and-design` at main 5cecc6a; fork `StGerman/nat20` `master` at 8e7a26e, `upstream` fetched the same day; table pin 6590f11; contract 1.0.0-dev.82. Scope: `docs/scope/srd-bestiary-scope.md` (Yan, Proposed, same branch, not yet accepted). Stas answered the scope's §9 and this page's §15 on 2026-12-12 (next section); the page is written for those answers, and §15 still says in one line each what the other answers would have changed. It answers the six questions of the scope's §6 by number (§4). The choices with real alternatives are in decision 0132 (Proposed); §15 lists them as questions. Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read of §10 were made on 2026-12-12; §16 says what they changed.


## Stas's answers (2026-12-12)

Stas answered in the thread, 11:44Z: «Что входит в коробку - Все да», «Как это сделано - Да», and two changes to question 9:

- The scope's §9: Recharge moves here, Unconscious and Deafened go to New trades, Petrified and the Basilisk are held (question 5, Lev's recommendation), the box is stock. PR 10 is dropped: 25 PRs, 119 to land, 1 held.
- Questions 2 to 8: yes, as recommended.
- Question 9 (a), changed: no service fields in registry files. A block's account lives in its own test file, `core/tests/data/monsters/<id>.test.json`, beside the seed, not in the block. It sits in the tests' tree, not next to the block, because core's registry loader reads every `.json` under `assets/registries/` as an entry.
- Question 9 (e), changed: a batch is split after its fifth "Changes recommended" verdict, not its third.
- Question 9 (b), (c), (d) and (f): yes.

## 1. Summary

At this exit a player notices nothing: no scene places a new monster (scope §5, 0 of 5). The first time a scene names one, three things come back to the player that the table cannot do today: a foe holds a hero and the hero must spend a turn to break free or stay held; a roar leaves a hero unable to step closer; a swarm cannot be knocked down or pinned and bites more weakly once half of it is dead.

The moment a player would retell: "the snake had her, and I could have finished the goblin, but I cut her loose instead." The question the grapple puts to the party is whose turn is spent on getting free. Neither answer is free: the escape costs the held hero's action and can fail; leaving it costs Speed 0 and Disadvantage against everyone but the holder.

The carrier is already on the wire. A condition is a core effect named `effect.condition.<word>`; the adapter turns its arrival and its end into the public events `condition_added` and `condition_removed` and into `conditions` in state; the Rust table already has a line for each of the 14 conditions. This page adds one fact to that record (who laid the condition), one policy rule (a scripted monster uses its block's own actions) and no memory in any prompt.

## 2. Where this page differs from the scope

Said once, here; §15 asks Stas.

1. **The scope leaves all table-side work out. One piece of it is not seat work, and without it the box's rules never fire at a table.** The server's monster policy (`scripted_action`, MON-6) knows two things: a weapon attack and the goblins' Nimble Escape. 7 of the 20 rule-bound monsters lay their condition through an action that is not a weapon attack: Constrictor Snake and Giant Constrictor Snake (Constrict, a save), Lion (Roar), Mummy (Dreadful Glare), Pirate (Enthralling Panache), Quasit (Scare), Bugbear Stalker (Quick Grapple). So does every Recharge action of the 12. Cost to the player: a snake that only bites and a lion that never roars. I put one policy rule in this box (rule T1, PR 24). It is Rust in `crates/nat20-api-server`, which the port's freeze does not hold.
2. **The count is not all data.** The per-item list tags a monster by its conditions, not by its sentences. Giant Frog and Giant Toad swallow (Blinded, Total Cover); the Mummy's fist lays a curse; the Animated Rug of Smothering blinds and suffocates. Among the 88 "data" blocks the Brown Bear attacks with two different weapons and only its Claw knocks Prone, and the Ghoul's Claw calls a save. So a block accounts for every SRD entry by name, carried or dropped (rule B3), a block that cannot be made honestly is held with a reason, and the exit counts "landed or held", not 108 (§14 row 3).
3. **Goblin Minion is among the 88 and is already on `master`** (`monsters/goblin_minion.json`, upstream's commit 5c3be99, in with the sync of 2026-12-11). It needs its seed row and test, not a block. The count is Yan's.
4. **Petrified has no way back in tier 1.** §15 question 5.

## 3. Records

| Fact | Who writes it, when | Who reads it | Where the player sees it |
|---|---|---|---|
| A condition on a creature (`effect.condition.<word>` in core; `conditions` in state; `condition_added` / `condition_removed`). Exists. | The engine, when a hit's rider or a failed save lays it, and when it ends | Every state view, the seat's lines and sheet, the Narrator, the AI players' situation, the monster policy | The seat line ("в захвате"), the sheet, the narration |
| Who laid it (`by`). **New**, §7 | The adapter, from the effect's applier in core, with the condition | The Narrator and AI players (state, any later round), Dina (the event), the monster policy (T1: a hold by this monster), the seat's words after the cutover | The right creature is named as the holder, three rounds later too |
| A grapple's escape DC and its holder | Core, on the effect instance, from the block's attack or action | The engine's escape check and its end rules (G5, G6) | Only the outcome; the DC is the roll's `against`, DM view |
| Condition immunities of a block (a list of condition words) | The block's author | The engine, when an effect would be added; the monster policy (T1), server-side through the adapter, to skip an immune target | By absence only: the condition never appears. In this box the reachable cases are few (an ally's bite that fails to knock a swarm Prone); the event that says "it did not take" is Out (§11) |
| The SRD seed: per monster, the numbers and the names of its entries (`core/tests/data/srd-5.2.1-monsters.json`). **New** | One PR, once, from the SRD export; never a block PR | The numbers test, the accounting test, Yan's sweep for the count | Never. It is why a wolf's bite hits as the book says |
| A block's account of its SRD entries (its test file, `core/tests/data/monsters/<id>.test.json`). **New** | The block's author | The accounting test, the reviewer, a writer choosing a monster for a scene (through the PROGRESS.md note), the later box that restores a dropped entry | A monster never does at the table less than its note says |
| The landed list: the Monsters table of the fork's `docs/PROGRESS.md`. Exists (decision 0037) | Each block PR, a row per block | Stas, Yan, a writer | Never |

Cut: a list file of its own (the block and PROGRESS.md already hold it); a record of immunity in any player view (Rule 3: stat-block data); a per-block count in a test (the seed is the count).

## 4. The scope's questions, by number

1. **PR split and the pin.** Three lanes, each serial inside, parallel to each other and to the hero's core half (§12). Rules and kit PRs are the only ones that touch `core/src/`, `.lua` or `assets/registries/.schemas/`; a block PR is JSON plus its account files and one test file (rule B1), so 11 of the 20 core PRs share only `docs/PROGRESS.md` with the hero's half, in a table the hero's half does not touch. `.schemas` is never merged by hand: rebase, regenerate, and `checked_in_schemas_are_up_to_date` is the guard. `docs/PROGRESS.md`: block rows go to Monsters, where only this box writes and its batches are serial; rule rows go to General, where the hero's half writes too, and the second to merge rebases and re-pads. The table pin moves twice for this box, after the rules and at the close, besides ENG-53's own; a pin PR pins `master`'s head and lists every core PR between the two revs, whichever lane asked for it, so a pin for the hero carries the bestiary's blocks for free.
2. **The factory.** §6. An agent is given the block's seed row, its SRD page, and the brief with one worked block per part. Two tests catch a wrong number before a green verdict: the seed checks itself (a garbled row fails its own arithmetic), and each block is compared with its seed row, which its author cannot edit. A source enters in one place, the seed PR, with its attribution file; a block without a seed row fails (rule B2), so no block PR can bring a source and none needs a licence check.
3. **Grapple escape and swarms: no new command or event.** Escape is a core action with two variants, so it arrives in `legal_actions` and `submit` like any option with variants (`OptionVariant`, `needs_variant`); its roll is logged like any roll. A swarm is one creature with one handle. The contract changes for a different reason: who laid a condition (§7).
4. **Views.** Condition immunity: no view. It is stat-block data (Rule 3), read only by the engine and, server-side through the adapter, by the monster policy (T1). Swarms: no new view; the DM already has the block id (`creature_placed`), players see a creature with a health band.
5. **The landed list.** No new file. The machine side is each block's account file in `core/tests/data/monsters/`, checked against the seed in `core/tests/data/`; the readable side is the Monsters table of `docs/PROGRESS.md`, which Rule 6 already asks for. Both are core tests and core's own notes, which `master` may hold.
6. **Player-facing lines.** Five, in §10: two option labels, two refusals, one changed line. They land in the table's words after the cutover (PR 26), not in this box; Vera reads them now so the PR has her answer waiting.

## 5. Rules

Each is a statement a test with no model can check. SRD 5.2.1 wording is in the Rules Glossary and the stat blocks; clause names are the SRD's.

**Conditions and swarms (core tests).**

| Id | Rule |
|---|---|
| G1 | Grappled: Speed is 0 and Dash does not raise it. |
| G2 | Grappled: Disadvantage on attack rolls against any target but the holder; none against the holder. |
| G4 | A Grappled creature has the action Escape: a Strength (Athletics) or Dexterity (Acrobatics) check, its choice, against that grapple's escape DC. Success ends the condition; failure spends the action and nothing else; it may be tried again on a later turn. |
| G5 | The grapple ends when the holder is Incapacitated, at 0 Hit Points, dead or gone. |
| G6 | The grapple ends when the distance between the two exceeds the grapple's range (a push, Forceful Blow). |
| G7 | A grapple source holds as many creatures as its block says, one unless stated (Giant Crab: two). At that number the attack can target only a creature it already holds. |
| G8 | A rider lays Grappled only on a target of the block's stated size or smaller. |
| G10 | What a block ties to its grapple (the Crocodile's Restrained) starts and ends with it. |
| Fr1 | Frightened: Disadvantage on ability checks and attack rolls while the source is alive and in the same fight. This stands in for "within line of sight" until vision is in core (Own hero, E11); PROGRESS.md says so. |
| Fr2 | Frightened: a willing move whose path comes at any point closer to the source than its start is refused, `condition_prevents`, and spends nothing. Forced movement is not refused. |
| Fr3 | Frightened and Charmed end at the boundary their source states (the start or end of the source's next turn), or on the repeated save the block states. |
| C1 | Charmed: the charmer is not a valid target for the charmed creature's attacks and damaging actions (`invalid_target`). |
| I1 | An effect `effect.condition.<word>` is never added to a creature whose block lists `<word>`, from any source; the rest of the action (its damage) still applies. |
| I2 | Immunity is by word. A block may list a word core has no effect for yet; it holds from the day that effect exists, with no change to the block. |
| S1 | A swarm may end its move in another creature's space, and another creature in a swarm's. |
| S3 | A swarm regains no Hit Points and gains no Temporary Hit Points. |
| S4 | A swarm's attack deals its lower dice while the swarm is Bloodied. |
| R1 | Recharge X–Y: after use the action is not offered; at the start of each of the monster's turns the engine rolls 1d6, a roll with an id (Rule 4), and offers it again on X or more. |

Held: Petrified (SRD 5.2.1's Incapacitated, Speed 0, Advantage against it, failed Strength and Dexterity saves, Resistance to all damage, immunity to Poisoned) waits with the Basilisk for a box that brings a way back from stone (Stas, 2026-12-12); no exit row checks it.

Left out on purpose, each with a PROGRESS.md note and its taker: G3 Movable, the holder dragging the held (no policy drags; the Bugbears' Abduct is dropped with it); G9 release at will; C2 Social Advantage (no monster rolls a social check against a hero; it goes to the box that lands Charm Person); S2 a swarm through a Tiny opening (Walls and cover); immunity to Exhaustion is accepted as a word and not enforced (no monster eats). §15 question 3.

**Blocks (core tests and the review).**

- B1. A block PR's diff holds only JSON under `assets/registries/monsters/`, `items/`, `actions/monster/` and `effects/monster/`, one account file per block, `core/tests/data/monsters/<id>.test.json`, one new test file `core/tests/srd_bestiary_<batch>.rs`, and rows in the Monsters table of `docs/PROGRESS.md`. No `.lua`, nothing under `core/src/` or `.schemas/`, never the seed. A block that needs more is not a block PR: its part goes to the kit (PR 4) first, or the block is held.
- B2. Every block under `monsters/` has an account file whose `source` names a seed row, or an entry in the test's fork-side map for upstream's blocks, or is on the test's short list of blocks that are not the SRD's (`goblin_tank` and `training_dummy` today). Upstream's own block files (`goblin_boss`, `goblin_minion`, `goblin_warrior` today) get no account file: their account lives in a fork-side map in the test file, so this box adds no new difference from upstream to them.
- B3. Every entry name in a block's seed row (each trait, action, bonus action and reaction) is in the account file's `entries`, with the id of the item, effect or action that carries it, or in its `dropped`, with the box that will bring it or `none`. Each carrier id exists and is reachable from the block.
- B4. Every other speed, sense, damage resistance, immunity or vulnerability and condition immunity in the seed row is carried by the block or named in the account file's `dropped`. Today other speeds and senses are always dropped; condition immunities and damage modifiers are always carried.
- B5. `stat_blocks_match_the_srd` compares each landed block, as the engine spawns it, with its seed row: AC, Hit Points and hit dice, walking Speed, CR, XP, PB, the six scores, each skill and save bonus, each attack's bonus, damage dice and type, each save's ability and DC, each escape DC.
- B6. Each action or trait that lays a condition or uses a rule of §5 has its own test in the batch's file (scope exit row 2).
- B7. A seed row is landed, or carries `held` with a reason; `held` changes only in a PR of its own.

**Table (table tests).**

- T1. On its turn a scripted monster uses at most one action and one bonus action under this rule: for each, the first one its block lists (under `actions`, then under `bonus_actions`) that lays a §5 condition or carries Recharge, that the engine offers, and that has a fitting hostile in range; then it attacks with whatever the engine still offers (where the block's Multiattack lets the action replace an attack, the engine says so). A fitting hostile for a condition action is one the engine accepts as a target, that has neither the condition nor a hold by this monster, and that is not immune to that condition (its block's list, read by the server through the adapter, never through a view; a box that grants a hero a condition immunity adds it to this check and to I1); a 24-hour immunity to one source, such as the Mummy's glare, is dropped with a note until a box records it. A Recharge action that lays no condition needs only a hostile in range. An area is aimed at the nearest fitting hostile. Every other listed action (the Goblin Boss's Redirect Attack) is untouched. The engine alone knows what a Multiattack or a Recharge allows: the policy counts no attacks and rolls nothing.
- T2. Every `effect.condition.<word>` in the pinned core's registry is a contract `Condition`, or an Exhaustion level.
- T3. Every block in the pinned core's registry spawns through the scene file's short id.
- T4. `condition_added` for Grappled, Frightened or Charmed carries `by` whenever a creature in the scene laid it, and state carries the same pair until the condition ends.
- T5. No player view, `text` or `message` carries an escape DC, a save DC, an immunity or a recharge roll (the visibility scan).

## 6. The factory

**The seed** is the SRD side, written once. `core/tests/data/srd-5.2.1-monsters.json`, numbers and entry names only, in the layout of the table's own excerpt (`crates/nat20-api-server/tests/data/srd-5.2.1-monsters.json`), with `ATTRIBUTION.md` beside it. It is taken by a script, not typed, from the SRD 5.2.1 export in the project's shared files (`dnd-wiki/data/srd-5.2.1-monsters.json`, 330 blocks, CC-BY-4.0), for the 120 monsters of this box and the 11 SRD blocks already tested. Before it merges it is compared once with the 5e-bits SRD 5.2 numbers beside it (`dnd-wiki/data/5e-database/srd-5.2/monsters.json`); every disagreement is listed in the PR, and such a row is `held` until someone reads the official page (§15 question 7). 5e-bits is the check, never the source (Rule 7 knows one of its bugs).

A standing test checks the seed against itself: Hit Points are the average of the hit dice; the dice's flat part is the number of dice times the Constitution modifier; each modifier follows its score; each save and skill bonus is the modifier plus zero, one or two times PB; XP follows CR, where CR 0 allows 0 or 10. The three blocks Rule 7 names as garbled would fail it; none is in this box.

Known first failure: the SRD gives most CR 0 blocks XP 10 (the Rat, the Commoner) and a few XP 0, and core's `experience_by_challenge_rating` pays 0 at CR 0. The seed keeps the book's numbers; PR 1 gives a block an XP override for CR 0, so the Commoner row it moves onto the seed passes, and the rules table is not changed (Rule 5: fixed in core, not the row skipped).

**A block's account** is its own test file, `core/tests/data/monsters/<id>.test.json`, which only the tests read; the block itself carries no extra field (Stas, 2026-12-12). The ids here are examples:

```json
{
    "source": "constrictor-snake",
    "entries": { "Bite": "item.constrictor_snake_bite", "Constrict": "action.monster.constrictor_snake_constrict" },
    "dropped": { "Swim Speed": "water", "Blindsight": "own-hero" }
}
```

`dropped` names a box from a fixed list: `own-hero`, `wings`, `water`, `new-trades`, `summons`, `walls`, `long-tail`, `godmother`, `none`. `none` is an entry no box brings (the Mummy's curse); the sweep reads them.

**The brief** is a section of the fork's `CONTRIBUTING.md`, "Adding an SRD stat block": the three inputs (the seed row, the SRD page of that monster, the kit's worked blocks), rules B1 to B7, and the one rule for a sentence no part carries: drop it by name or stop and hold the block; never approximate it. Sources for this box are the SRD export and our own words only. Foundry is allowed by Rule 7 and not used, so there is no record tag to check.

**The review** (`/code-review high`) reads each block beside its SRD page for what no test sees: that each carrier does what its sentence says, and that each dropped entry names the right box. A batch is one CR band, at most 18 blocks. A batch that gets its fifth "Changes recommended" verdict is split: the blocks with open findings move to a new PR (Stas, 2026-12-12); the batch's fifth verdict also holds it for his `/lgtm` (decision 0125).

**A rule lands with a block that proves it**: Grappled with Giant Crab (a rider on a hit) and Constrictor Snake (a save), Frightened with Lion, Charmed with Pirate, swarms with Swarm of Rats, Recharge with one monster that needs nothing else.

## 7. Contract

Goals: (1) at any later round the record says who holds, frightens or charms whom, so nobody has to remember an event; (2) no DC and no stat-block fact reaches a player view; (3) additive within v1 (Rule 2).

| Change | Type | View (Rule 3) |
|---|---|---|
| `condition_added.by: Option<Handle>`: the creature that laid the condition, when one did | new optional field on an existing event | as the event: public. `source` stays absent |
| `condition_sources: Vec<ConditionSource>` on `CreatureFull`, `CreatureObserved` and `Sheet`, left out when empty; `ConditionSource { condition, by }` | new optional field, new struct | wherever that creature's `conditions` are shown, for the conditions shown there |
| `RollKind::Recharge`, rolled by the monster at its turn's start (only if Recharge moves in) | new enum value | DM only, so it reaches no seat: whether an ability is back is stat-block data |

Filled for Grappled, Frightened and Charmed, whose rules name their source. The holder of a grapple is never hidden from the held. `contract/protocol.md` gets the visibility row, the sentence that `by` is logged with the condition, and, if Recharge moves in, the rule that a `recharge` roll is DM only, as the world `table` roll is in protocol §4.13 (a second fixture shows one in DM view only); one fixture, a Giant Crab against the Fighter, shows `condition_added` with `by`, the Escape option with its two variants, a failed and a passed escape, and `condition_removed`. Escape, the refusals (`condition_prevents`, `invalid_target`) and swarms need no contract change: they use what is there. The policy PR (24) changes no request or response and says so (Rule 1).

When vision lands (Own hero, E11) a source the viewer cannot see becomes possible for Frightened and Charmed; that design decides what `by` shows then.

## 8. Carrier for each owed row

No board was given and the box places nothing in a pack or scene, so no `owed` row is paid or opened here. Zoya's board check (§16) is where a row would surface. Placing a monster is story work (scope §3).

## 9. Failure

| Roll | Failing it brings |
|---|---|
| A save against a grapple (Constrict, Quick Grapple), or being hit by a grappling attack | Held: Speed 0, Disadvantage against everyone but the holder. The way back is on the next `legal_actions`: Escape, or kill or push the holder |
| The Escape check | The action is spent, the hero is still held and may try again next turn. The stake is visible before choosing: this turn's attack |
| A save against Roar, Dreadful Glare or Scare | Frightened until the stated boundary: the hero cannot step closer and still can throw, shoot, help or hold |
| A save against Enthralling Panache | Until the pirate's next turn the hero cannot strike the pirate and can strike anyone else |
| Petrifying Gaze, failed twice | Petrified, with nothing in tier 1 that ends it: why the Basilisk is held (§15 question 5) |

No model is in any of these loops: the engine rolls, the policy is scripted. If the Narrator does not answer, the seat's own line from the event still says who is held. An AI player that does not answer falls back as it does today.

## 10. Player-facing lines (for Vera, alone)

Russian is the seat's text; the English after the slash is a plain translation for the read, not the English seat's own wording. «Воин» stands for the player's hero.

A snake has caught your hero. The table prints:

> Воин в захвате. / The Fighter is held.

Your list of choices now has two new lines:

> Вырваться из захвата: силой / Break free: by strength
>
> Вырваться из захвата: ловкостью / Break free: by agility

A friend kills the snake before you break free. The table prints:

> Воин больше не в захвате. / The Fighter is no longer held.

A crocodile has your hero in its jaws. The table prints:

> Воин в захвате. Воин в путах. / The Fighter is held. The Fighter is bound.

A lion roars. The table prints:

> Воин в страхе. / The Fighter is frightened.

You choose to walk up to the lion. The table answers:

> Страх не пускает тебя ближе ко льву. / Fear will not let you go closer to the lion.

A pirate smiles at your hero. The table prints:

> Воин под чарами. / The Fighter is charmed.

You choose to strike the pirate. The table answers:

> Ты под чарами и не можешь ударить пирата. / You are charmed and cannot strike the pirate.

(For the thread, not for Vera: the option labels and the two refusals are new; "больше не в захвате" replaces "вырывается из захвата", which is wrong when a friend frees the hero; the crocodile pair, "в захвате", "в страхе" and "под чарами" are today's lines in `condition_lines`, shown where they have not been before. Today's refusals would be "Твоё состояние сейчас не даёт это сделать." and "Эта цель не подходит.")

## 11. Out

- The seat's words, the sheet and the Narrator's prompt: after the cutover (scope §3). PR 26 carries the five lines; it is on the list so that someone owns it, and it is not an exit row.
- A record that an immune creature did not take a condition: it goes to the first box where a hero lays one (New trades' spells), as a DM-only event, so the Narrator tells "it does not take" from the record. Until then the only case is an ally's bite failing to knock a swarm Prone.
- A new check for the narration judge on who holds whom: proposed when a trace shows the error. Dina's `condition` rule already flags a condition told without its event.
- A hero grappling, frightening or charming a monster, and what the policy does when a monster is Frightened: the boxes that give heroes those powers.
- Placing any of these monsters: Zoya and Stas.
- Unconscious as an effect, and Deafened: New trades (scope §9 question 2).

## 12. PRs

`<id>` is the row id Yan files. Core PRs branch off `master` and merge with a merge commit; none waits for Stas (decision 0125), except a PR that reaches its fifth 🟠, which waits for his `/lgtm` (decision 0125, as amended by 0126). ENG-53 and its pin are their own row and not counted here.

**Rules and kit (core, serial).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 1 | `core/srd-bestiary-<id>-srd-seed` | The seed with its attribution; the numbers test reads it (the 11 rows in Rust and Goblin Minion move to it); the seed's self-check; the accounting test (B2 to B4, B7), with an account file for each of the fork's own SRD blocks and the map for upstream's; the CR 0 XP override (§6); the brief | scope and design accepted |
| 2 | `core/srd-bestiary-<id>-condition-immunity` | I1, I2 | 1 |
| 3 | `core/srd-bestiary-<id>-pilot-blocks` | Six blocks, one per part: Rat, Skeleton, Brown Bear, Ghoul, Bandit Captain, Giant Wolf Spider; in the PR body, which of them merged as JSON only | 2 |
| 4 | `core/srd-bestiary-<id>-monster-kit` | Each part the pilot could not express (expected: a Multiattack over two named attacks, a rider bound to one of several attacks); one PR per part if a part needs Rust | 3 |
| 5 | `core/srd-bestiary-<id>-grappled` | G1 to G8, G10, the Escape action; Giant Crab, Constrictor Snake | 4; ENG-53 for G10's test |
| 6 | `core/srd-bestiary-<id>-frightened` | Fr1 to Fr3; Lion | 4 |
| 7 | `core/srd-bestiary-<id>-charmed` | C1, Fr3; Pirate | 4 |
| 8 | `core/srd-bestiary-<id>-swarms` | S1, S3, S4; Swarm of Rats | 2, 4 |
| 9 | `core/srd-bestiary-<id>-recharge` | R1; one monster that needs only Recharge | 4 |
| 10 | — | Dropped: Petrified and the Basilisk are held (Stas, 2026-12-12) | — |

**Blocks (core, serial among themselves, beside the rules from PR 4 on).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 11 to 18 | `core/srd-bestiary-<id>-blocks-cr-<band>` | The data blocks of one CR band: 0, 1/8, 1/4, 1/2, 1, 2, 3, 4 (81 in all: the 88 less the six of the pilot and Goblin Minion) | 4 |
| 19 | `core/srd-bestiary-<id>-blocks-grapplers` | The other 11 grapplers | 5, ENG-53 |
| 20 | `core/srd-bestiary-<id>-blocks-fear-and-swarms` | Mummy, Quasit, Swarm of Crawling Claws, Swarm of Venomous Snakes | 6, 8 |
| 21 | `core/srd-bestiary-<id>-blocks-recharge` | The other 10 Recharge monsters | 9, 5, 6, ENG-53 |

**The table (serial).**

| PR | Branch | Lands | Waits on |
|---|---|---|---|
| 22 | `table/srd-bestiary-<id>-pin-rules` | The pin after the rules, and the two tests that prove it (rules T2, T3) | 2, 5 to 9 |
| 23 | `table/srd-bestiary-<id>-condition-by` | §7 under Rule 1: crate, protocol, the Giant Crab fixture, changelog, generated files, then the server | 22 |
| 24 | `table/srd-bestiary-<id>-policy-block-actions` | Rule T1, with seeded fights as tests: a Constrictor Snake holds a hero; a Lion roars once, then rends a hero already Frightened; a Lion does not roar at a party-side block immune to Frightened; and the Mill's and the road's existing fights play as before (Zoya's ask) | 23 |
| 25 | `table/srd-bestiary-<id>-pin-close` | The closing pin; rule T3's count floor set to the landed number | 11 to 21 |
| 26 | `table/srd-bestiary-<id>-words-held-and-afraid` | §10's lines in the Rust table's words, with Vera's answer quoted | CON-55, 23; not an exit row |

25 PRs: 20 core (9 rules and kit if the kit is one PR, 11 of blocks) and 5 table. 120 monsters accounted for: 119 to land, the Basilisk held; 118 blocks to write.

## 13. Risks

1. **The "data" blocks are not data.** If most blocks need a part core lacks, the block PRs wait on a kit nobody sized. Cheapest test: PR 3, six blocks before any batch, reported as "n of 6 merged as JSON only". Under 4 of 6, Yan reprices before PR 11 opens.
2. **A grapple needs facts on one effect instance** (its holder, its DC, its range, how many it holds). If core's effects cannot carry them, PR 5 grows from registry JSON to engine code. Cheapest test: PR 5's first commit is G4's test alone.
3. **Upstream has started his own monsters** (`goblin_boss`, `goblin_minion`, `goblin_tank`, `goblin_warrior`, `training_dummy` on `upstream`). A sync that brings one of ours keeps one copy (Rule 6); the seed test says which copy matches the book.
4. **A swarm in another creature's space** meets core's Occupied Space rule and the table's `no_room`. If S1 costs more than a test and a flag, it is dropped with a note like S2 and the three swarms still land.

## 14. Exit rows

The scope's five, refined, and one more. Each names its lowest layer (decision 0080). None needs a model, a run or Stas.

1. Every rule in §5's first table has a core test, and every clause left out is a note in PROGRESS.md: core test, no model.
2. Every landed block passes B5 against its seed row, and B6 holds for it: core test, no model.
3. Every seed row is landed or held with a reason (B7); B2 to B4 hold for every landed block; each has its PROGRESS.md row. The closing PR reports "landed n, held m" with the reasons: core test, no model.
4. The table pins a core rev that holds them, and T3 passes with the count floor at n: table test, no model.
5. T2 passes, and the Giant Crab fixture replays (T4): table test, no model.
6. A scripted Constrictor Snake holds a hero, a scripted Lion frightens one and skips a party-side creature immune to Frightened, each in a seeded fight (T1): table test, no model. This takes the place of the scope's recommended scripted fight and costs no subscription run.

## 15. Decisions for Stas

The scope's three, if answered the other way:

- Recharge stays with the Godmother: PRs 9 and 21 and the `RollKind` change go; 23 PRs, 108 accounted for.
- Unconscious and Deafened stay here: two more rule PRs with no block and no reader in this box; 27 PRs.
- The box must show a monster to a player at its exit: one text scene with a grappler (story work, Zoya and Stas), PR 26 moves before the exit, and the exit gains a live run. Not designed here.

Mine:

1. **This page stands on a scope that is Proposed.** My procedure says to stop until a scope is accepted; the calling thread asked for both drafts on one branch, so both reach you together. Recommendation: read the scope first; wherever your answers to its §9 differ from Yan's, the lines above say what changes here.
2. **One policy rule in this box (rule T1, PR 24)?** Recommendation: yes. Without it 7 of the 20 rule-bound monsters and every Recharge action never do what they landed for. Cost: one server PR and its seeded tests (snake, lion, an immune party-side creature skipped, and existing fights unchanged).
3. **Leave out the clauses nobody reads (drag, release, Social Advantage, a swarm through a crack), and treat "line of sight" as "in the same fight" until vision lands?** Recommendation: yes, each with its note and its taker. The other way: four more clauses with tests, and a policy that drags, which no one asked for.
4. **The exit counts "landed or held with a reason", not a fixed 108 or 120?** Recommendation: yes. A fixed number pays an author to approximate the sentence that will not fit.
5. **Petrified and the Basilisk.** The record shows: the SRD's Petrified has no duration, tier 1 has nothing that ends it, and a party keeps its conditions across scenes. A hero who fails the gaze twice is stone for the rest of the campaign. Yan's recommendation keeps Petrified so the Basilisk lands. Mine: hold both until the box that brings a cure. Cost: 119 landed and 1 held (still 120 accounted for), 118 blocks to write; one PR fewer (PR 10).
6. **Who laid a condition, on the wire (§7)?** Recommendation: yes; additive, public, three conditions.
7. **Who reads the official SRD page when the export and 5e-bits disagree on a number?** Recommendation: the row stays held and is listed for you; you or someone you name settles it with one look. Expected: few; 3 of 330 are known and none is in this box.
8. **PR 26 stays on this list behind the cutover?** Recommendation: yes, as a row Yan files that is not an exit row; otherwise the first pack with a grappler shows the Escape option in English on a Russian seat and answers a frightened hero with "Твоё состояние сейчас не даёт это сделать."
9. **Rules I follow where CLAUDE.md is silent; say no to any.** (a) A block's account lives in its own test file under `core/tests/data/monsters/`, never as a field in the block (changed by Stas). (b) The fork may hold a numbers-only SRD excerpt with its attribution under `core/tests/data/`. (c) The brief lives in the fork's `CONTRIBUTING.md`. (d) A rule PR lands with one block that proves it. (e) A batch is split after its fifth "Changes recommended" verdict (changed by Stas). (f) The pin PR carries the two tests that prove the pin.

## 16. Zoya and Vera

Both read this draft on 2026-12-12; their answers are quoted verbatim in the PR that brings it (Vera from the cloud fallback). What they change here:

1. The Giant Spider's web (Zoya, board item 1). The Godmother's sleepers rest on her web being a thing you can attack and cut. So the web is never dropped: PR 21 carries the web as its block writes it (its own Armor Class and Hit Points), or the Giant Spider stays with the Godmother. The Godmother pass names PR 3 (Giant Wolf Spider) and PR 21 (Giant Spider) as its carriers.
2. Person or beast (Zoya, item 2). `is_person` counts every type but Beast as a person, so a Skeleton would ask for a custom. Owed before the first placement of a non-beast foe, not before this exit: a person test that follows the bible, with type and languages in the seed row for it to read.
3. Petrified (Zoya, item 3) adds to question 5: a pack that places the Basilisk owes a way back from stone and a deed for the stoning.
4. The §10 lines are not final. Vera: the refusals read "like a form rejecting my application", fear "is not a locked gate", «в путах» is the wrong picture for jaws, a dead snake "doesn't let go", and «силой / ловкостью» is a guess without knowing the hero. Zoya: the imperfective «Вырываться из захвата», each refusal names the one who stopped it, never the hero's feeling, and the list should not offer what the engine will refuse. PR 26 rewrites them and takes them back to Vera; it is not an exit row.

## Sources

- `docs/scope/srd-bestiary-scope.md`; `tasks/srd-bestiary/milestone.md`, `ENG-53.md`; `docs/roadmap.md`, "Order now" and "SRD tier 1"; CLAUDE.md Rules 1 to 8; decisions 0037, 0080, 0125, 0126.
- The per-item list `srd-coverage/tier1-classification-2026-12-11.csv` and the SRD 5.2.1 export `dnd-wiki/data/` in the project's shared files (the stat blocks and glossary entries quoted in §2 and §5).
- Fork `master` 8e7a26e: `assets/registries/effects/conditions/`, `monsters/`, `.schemas/monster.schema.json`, `core/tests/monster_stat_blocks.rs`, `monster_registry.rs`, `schema_freshness.rs`, `docs/PROGRESS.md`, `CONTRIBUTING.md`, `FORK.md`; `upstream` for his monsters.
- This repo: `crates/nat20-api-server/src/adapter/conditions.rs`, `monster.rs`, `game.rs` (`scripted_action`, `log_condition_changes`, `listing`); `crates/nat20-api-contract/src/vocab.rs`, `events.rs`, `state.rs`; `contract/protocol.md` §5; `crates/nat20-table/src/seat_lines.rs` (`condition_lines`), `words.rs`; `crates/nat20-devkit/src/dina/rules.md`.
