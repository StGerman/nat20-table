# Things («Вещи»): system design

Status: Proposed. Lev Neiman, 2026-12-24, branch `table/things-scope-design` at main 9192f4c; fork `StGerman/nat20` `master` at 94782d6; contract 1.0.0-dev.90; studio at bd76b5a. Scope: `docs/scope/things-scope.md` (Proposed, same branch, not yet accepted). It answers the five questions of the scope's §7 by number (§4) and gives a view on each of its §8 questions (§17). The one choice with real alternatives is decision 0154 (Proposed). Author's read: this page carries no verdict on itself. Zoya and Vera have not read it yet (§18).

## Stas's answers (2026-12-24)

Stas answered §17 and the scope's §8 in the thread at 16:48Z. Where the sections below still say otherwise, this section wins; the body is rewritten when the rows are filed.

1. **Identification: yes as refined.** A thing is known when found unless the pack lays it as unknown; then a Short Rest reveals it (§9, PR 24).
2. **Arrows are not counted** («Стрел не считаем»). Rules A1 to A4 and `ammunition_recovered` are cut; ammunition lands as data, and a ranged weapon fires without spending any, as today. The studio's arrows-first work, the fighter's silent bow and the stat-block exception go with it: nothing runs out.
3. **All SRD gear and tools as data: yes** (PR 9).
4. **Items only in the A5E SRD are in this box, now** (decision 0152): 131 common and uncommon magic items (58 common, 73 uncommon) and about 60 gear items SRD 5.2.1 lacks, per the comparison of 2026-12-24 (`srd-coverage/a5e-vs-srd521/` in the shared files). Each is rewritten to 2024 terms in our registry with the A5E notice line, sorted into data, narrated and needs-a-rule by the same factory (§6), and lands in batches after PR 12; an A5E item that needs a rule of another box lands with it. A5E's own weapon and armour properties, its cultural weapons and its extra firearms are not taken; where A5E and SRD 5.2.1 share an item, the SRD's text stands (0152).
5. **Charges: C for v1.0, instances in v2.** Stas wants item instances, then parked them for v2, where they are needed more (16:59Z). Decision 0154 stays C, with v2 named under "Revisit when". T8 saves the spent counts with the attunements in the roster (Zoya's read).
6. **Wearing and wielding: in a fight too, by the SRD.** In a fight, drawing or stowing a weapon, or putting on or taking off a small worn thing, is the turn's one free object interaction; a Shield takes the Action, because SRD 5.2.1 dons and doffs it with Utilize (corrected 2026-12-25 in API-90: this line first said a Shield was free too); armour is changed only out of a fight, as its minutes say. `equip` and `unequip` (PR 14) are served in both modes for weapons and shields, and out of a fight only for armour.
7. **A line only for a thing that does something: yes** (§10). **The other cuts of §17 question 4: yes** (Loading waits for level 5, no +1 armour, no Tinderbox needed).
8. **Buttons' words come from the seat: yes** (17:09Z, «Вариант 1, присылает стол! Конечно же!»). Every thing's button and the sentence it sends come in `SeatThing.moves` from the lines file; the app draws them and keeps only «Дать…», which is the same for every thing.
9. **The made hero's pack: the SRD's whole pack** («целиком по SRD!»; the prologue before the Mill brings its own things anyway). PR 17 becomes a studio PR that names each template's SRD pack and the four backgrounds' gear, then its lock bump. The same studio PR adds what Zoya's 1A needs: Scenes 4 and 6 of the Mill name a rope or Manacles of the hero's own beside Snitt's rope, and the road's cards say whose rations they spend, the wagon's or the hero's (§11).
10. **T6 is dropped.** The pack's list says what is worth laying; it does not limit the Narrator (16:59Z: «список говорит ему что стоит положить но не ограничивает»). The list stays as advice in his prompt, and Zoya's queued amendment goes to her with Stas's answer.

## 1. Summary

A hero's pack starts to matter. Arrows run out and half come back after a fight. A found sword, shield or cloak can be put on, which the table cannot do today. A magic thing asks for a rest before it serves, and a wand says how many charges it has left.

The question this box puts to the player is one, asked by every thing that runs out: **is now the time to spend it?** The arrow, the flask of oil, the wand's charge, the one rest you can give to one thing.

The moment a player would retell: "The wand had one charge left, and the sheet said the last one might break it. I fired anyway. It crumbled in my hand." The stake is on the sheet before the choice, the engine rolls it, and the cost is real.

Like the bestiary, this is stock: no scene lays a magic thing until the writers put one in a pack. What a player sees at this exit without any new scene: arrows counted, and things that can be worn and wielded. Whether the made hero's pack is the SRD's whole pack or the lights-only list it is today is §17 question 9 (Zoya's choice 1A or 1B).

## 2. Where this page differs from the scope

Said once, here; §17 asks Stas.

1. **Nothing found can be put on today.** The contract has no `equip`. Items are equipped only when a pregen is built (`adapter/pregen.rs`); `give` and `loot` move pack items only (protocol §4.9). So the scope's first litmus phrase, «Надеваю плащ, который снял с гоблина», is not answered by attunement alone, and neither is a found sword. This page adds `equip` and `unequip` (§7). It is the first thing the player would miss.
2. **Armour +1 is Rare**, and so is +2 of every family (SRD 5.2.1, `magic-items/armor-1-2-or-3.md`, `weapon-1-2-or-3.md`). The scope's In names "+1, +2 or +3 on armour, a shield, ammunition and a wand" while its Out leaves rare items. This page lands +1 of weapon, shield, ammunition and the Wand of the War Mage. A magic bonus on armour has no item that reads it and is left out.
3. **Loading binds nobody at levels 1 to 4.** It limits a weapon to one shot per action for a creature with several attacks. No hero has Extra Attack before level 5. The word lands on the weapons; the rule waits for level 5.
4. **Counting arrows has a price outside this repo.** The studio's fighter template has a set of arms with a longbow and no arrows (`characters/templates/fighter.json`, `bow`). With the rule on, that bow is silent. The arrows go into the template first (a studio PR). And a creature from a stat block must never run out, or every goblin archer in the Mill stops shooting (rule A2).
5. **Identification costs more than "an unknown name in the views and one rule".** An item's registry id is public on six surfaces: the sheet, `ground_items`, the `use/<item>` option, `ledger` entries, the `item_*` events and the ground handle. Hiding a name means hiding the id on all six. §9 gives a smaller carrier and §17 a refinement.
6. **Fewer casts than counted.** The recount's "spells cast" column follows links. Weapon of Warning, Potion of Poison, Dust of Sneezing and Choking and Brooch of Shielding name a spell and cast none. No landing item needs Alarm or Identify to be built. Seven items wait on New trades' spells (§13).
7. **A Tinderbox that must be carried would put out today's torches.** No pregen carries one. It lands as an item; lighting does not ask for it.
8. **Not every thing gets a line of its own.** About 190 things get a name in both languages. A line of what it is for goes to a thing that does something: about 75. A bucket falls to its kind's line or to none, as a plain thing does today. A pack (Explorer's Pack) is never on a sheet and gets neither (§10).
9. **The scope's §7 has five questions**, not seven. All five are answered in §4.

## 3. Records

| Fact | Who writes it, when | Who reads it | Where the player sees it |
|---|---|---|---|
| What a creature carries and wears (core `Inventory`, `Loadout`; `Sheet.equipment`). Exists. | The engine, on `give`, `loot`, `pick_up`, `drop`, and now `equip` and `unequip` | The sheet, `legal_actions`, the Narrator, the seat | «При тебе», «В мешке» |
| How many of a thing that runs out (arrows, flasks, a Healer's Kit's uses): the count of copies in the pack. Exists (`ItemLine.quantity`). | The engine, when an attack or an action spends one, and when a fight's end gives half the ammunition back | `legal_actions` (no arrow, no shot), the sheet, the seat's state line | The thing's row says how many; a quiet line after a fight says what was picked up |
| Attunement: the items a creature is attuned to, at most three. **New**, on the creature | The engine, at the end of a Short Rest that names the item; ended at a rest, at death, or by choice | The engine (an item's magic works only for its attuned holder), the sheet, the roster, the Narrator | The thing's state line: not yours yet, or serves you |
| Charges spent, per item id, for the whole game. **New**, in the world, not on a creature (decision 0154) | The engine, when an item's action spends them; at dawn, by a roll with an id | `legal_actions`, the sheet, the last-charge roll | The thing's state line: how many are left; a public line when it is destroyed |
| Tool proficiencies of a creature. **New** | Core, from class, background and feat | The engine's check with a tool, the sheet, the Narrator when he picks a check | The tool's state line: trained or not |
| What a thing is called and what it is for, in Russian and English (`things/lines.json`). **New** as data; six lines exist in code | The line's author, once; Vera reads it | The seat, the Narrator (the same line, rule T5), the lines test | The row's name and its one line |
| The SRD seed for equipment and magic items (`core/tests/data/`). **New** | One script, once per source page | The numbers test; Yan's sweep for the count | Never. It is why a flask of acid deals what the book says |
| A magic item's account of its SRD sentences (`core/tests/data/items/<id>.test.json`). **New** | The item's author | The accounting test, the reviewer, the box that restores a dropped sentence | A thing never does less at the table than its note says |
| Whether a laid thing is still unknown. **New, only if Stas takes §9** | The adapter, at placement; ended by a rest or by the Narrator | Projection (the name each view carries) | «незнакомое кольцо» until the rest |

Cut, with the reason: a record of Loading (no reader before level 5); a magic bonus on armour (no uncommon item has one); a record that a Tinderbox was used (nobody is refused for lacking it); which slot of the body a slotless thing sits on (carried means worn, rule W1); per-instance state of any kind (decision 0154); a warning on the sheet for a Heavy weapon in weak hands (the roll's `advantage_sources` already names it for the Narrator; it comes when a trace shows a hero swinging one).

## 4. The scope's questions, by number

1. **The split, and what a charge is.** Three core PRs: attunement (PR 6), charges (PR 7), casting from an item (PR 8), each with an item that proves it. A charge is not a creature's resource. Core's inventory is a list of item ids with no instances, so a resource granted by the item refills when the wand is taken off and put on, or handed to a friend (checked in `resource.rs`: a resource an effect grants loses its uses when the effect ends, and is granted full again). The spent count is kept per item id in the world. It borrows the resource's words: regained on `daily`, by a dice amount, rolled with an id. Core's `partial_recharge` holds a fixed number, so the dice are the one new part. Decision 0154.
2. **Commands or options.** Both, each where the fact lives. Using a thing is an option: carrying it grants its action, as the Potion of Healing does today, so a wand, a scroll and a thrown flask arrive in `legal_actions` and resolve through `submit` with no new command. Attuning is a field on `short_rest`, because the SRD makes it the work of a Short Rest and the rest is already one atomic command. Wearing and wielding are two new commands, `equip` and `unequip`, beside `give` and `drop`. An item's charges and attunement stand on `ItemLine`, which only the owner's and the DM's sheet carry (§7).
3. **The lines file.** `things/lines.json` at the repo root, beside `arrivals/lines.json`, read the same way. Shape and test in §10.
4. **Identification in the views.** If Stas takes it: the DM's state carries the true id beside a stand-in; every other view carries only the stand-in's id and name («незнакомое кольцо»), because the true item is not in the engine's inventory until it is revealed. No view type gains a "maybe hidden" field (§9).
5. **Order.** §14. PR 1 is the starting gear and the tool proficiency type, so New trades' classes can name them. Core PRs branch off `master`; this box's lanes rebase onto `master` after the upstream sync merges, before PR 3 (the first to touch weapon code). New trades' one `mastery` PR touches only that field on base weapons; PR 5's magic weapons name a base and inherit it, so the two do not meet. The seven items that cast New trades' spells land last, in one sweep.

## 5. Rules

Each is a statement a test with no model can check. Clause names are the SRD 5.2.1's.

**Gear (core tests).**

| Id | Rule |
|---|---|
| A1 | An attack with an Ammunition weapon is offered only while the attacker carries a piece of the kind the weapon names. Each attack removes one piece. |
| A2 | A creature placed from a stat block never spends ammunition and never lacks it. |
| A3 | Core counts the pieces each creature spent in a fight. Asked at the fight's end, it returns half of each kind, rounded down, to the creature's pack. Magic ammunition is never returned. |
| A4 | With two kinds that fit (arrows and +1 arrows) the attack names one through a variant. With one kind nothing is asked. |
| H1 | Heavy: Disadvantage on attack rolls with a Heavy melee weapon under Strength 13, and with a Heavy ranged weapon under Dexterity 13. |
| L1 | Light: after an attack of the Attack action with a Light weapon, one Bonus Action attack with a different Light weapon in the other hand is offered that turn. Its damage adds no ability modifier unless the modifier is negative. Nick is New trades'. |
| P1 | A creature holds a set of tool proficiencies; a class, background or feat grants them by the tool's item id. |
| P2 | A check made with a tool adds the Proficiency Bonus if the creature is proficient with the tool, and has Advantage if it is also proficient in the check's skill. The bonus is never added twice. The creature must carry the tool. |
| U1 | A pack granted as starting equipment becomes its contents. A pack is never in an inventory or on the ground. |
| F1 | Acid, Alchemist's Fire, Holy Water, Oil and a Net are thrown in place of one attack of the Attack action, at a target within 20 feet (Net: 15). The target makes a Dexterity save against 8 plus the thrower's Dexterity modifier and Proficiency Bonus. The thing is spent whatever the save. |
| F2 | What a failed save brings is the item's own: 2d6 Acid; 1d4 Fire and Burning; 2d8 Radiant to a Fiend or an Undead only; covered in oil, with 5 extra Fire damage from the next Fire damage within a minute; Restrained until a DC 10 Strength (Athletics) check by the target or a creature within 5 feet, and a Huge or larger target is never caught. |
| K1 | A Healer's Kit is ten uses in the pack. One use stabilizes a creature at 0 Hit Points with no check. |

**Magic items (core tests).**

| Id | Rule |
|---|---|
| M1 | A magic weapon, armour or shield names a base item. Whatever it does not state is the base's: damage, properties, weight, and `mastery`. |
| M2 | A +N weapon adds N to its attack and damage rolls; a +N shield adds N to its Armor Class bonus; +N ammunition adds N to the attack and damage of the shot that spends it; the Wand of the War Mage adds N to spell attack rolls. |
| At1 | An item that requires attunement gives its effects and its actions only to a creature attuned to it. What its base gives (a shield's +2) needs no attunement. |
| At2 | A creature is attuned to at most three items, and to one copy of an item. A fourth is refused. |
| At3 | Attunement begins at the end of a Short Rest that names the item, one item per creature per rest, for an item the creature carries or wears. Ending one by choice takes the same place in a rest. |
| At4 | Attunement ends when the creature dies, and at the end of any rest at which it no longer carries the item. It survives taking the item off, and dropping and picking it up between rests. |
| At5 | An item may require a spellcaster; another creature's attempt is refused. |
| Ch1 | Charges spent are counted per item id for the whole game. The count survives `equip`, `unequip`, `give`, `drop`, `pick_up`, `loot` and a change of scene. |
| Ch2 | An action with a charge cost is offered only while that many charges are left. |
| Ch3 | At dawn each item that regains charges rolls its dice, with a roll id, and regains that many, up to its maximum. An item that works once a day is one charge that fully returns. |
| Ch4 | Where the item says so, spending its last charge rolls 1d20, with a roll id; on the stated number the item leaves its holder and is gone. |
| Cs1 | A spell cast from an item spends no slot and needs no components. Its level is the one the item states. Its save DC and attack bonus are the item's when the item states them, else the user's: the spellcasting ability modifier, or +0 without one, plus the Proficiency Bonus. Concentration is the user's. |
| Sc1 | A Spell Scroll's action is offered only to a creature whose class list has the spell. Its save DC is 13 and its attack bonus +5. The scroll leaves the pack when the spell is cast. |
| W1 | An item of a kind core has a slot for (headwear, cloak, gloves, boots, amulet, ring, armour, shield, weapon) works while it is in that slot. Any other magic item works while it is carried. |
| N1 | A narrated item's use is one `action`, with the item or the charge spent, and no other change of state. |

Left out on purpose, each with a PROGRESS.md note: Loading (level 5); a Net cut apart (its AC and Hit Points); oil poured on the ground and the Hunting Trap, Caltrops and Ball Bearings as ground (Wings' zones); the time to don armour; drawing a weapon as part of an attack (API-97); a thrown weapon leaving the hand (today's behaviour stays: it comes back); a crowbar's or a Climber's Kit's Advantage (the Narrator's to grant); spell components and what a focus replaces; a tool's own Utilize DCs (the Narrator picks from the ladder); crafting.

**Items (core tests and the review).**

- I1. An item PR's diff holds only JSON under `assets/registries/items/`, `actions/items/` and `effects/item/`, account files, one new test file and rows in `docs/PROGRESS.md`. No `.lua`, nothing under `core/src/` or `.schemas/`, never the seed. An item that needs more goes to its rule's PR first, or is held.
- I2. Every piece of equipment has a seed row, and `equipment_matches_the_srd` compares cost, weight, damage, properties, Armor Class and Strength requirement. Every magic item has a seed row, and the test compares rarity, attunement, charges and their regaining.
- I3. Every magic item, and every piece of gear with a rule of its own, has an account file whose `clauses` name each SRD sentence with the id that carries it, or put it under `dropped` with the box that will bring it.
- I4. A family (the +1 weapon, the +1 ammunition, Adamantine Armor, Mithral Armor, the Weapon of Warning, the Spell Scroll) has one member per base, written by a script from the base list. A test fails on a base without its member.
- I5. Each of the scope's 23 held items is in the seed with `held` and its box. `held` changes only in a PR of its own.

**Table (table tests).**

- T1. `equip{actor, item}` puts a carried item into its slot; what it displaces goes to the pack. `unequip` puts a worn or wielded item into the pack. In a fight only on the actor's own turn, at the cost the SRD gives it; armour never (protocol §4.20).
- T2. `attune` is refused at once when At2 to At5 say no. A wish it holds is granted at the end of the creature's next Short Rest; one that can no longer hold by then lapses, and the rest goes on.
- T3. Attunement, charges and tool proficiencies are on the owner's and the DM's sheet and in no other player's view, event, `text` or `message` (the visibility scan).
- T4. Every item of the pinned core that can lie on the ground has a Russian and an English name and a kind in `things/lines.json`. Every item with an action, an effect, charges or attunement has a line of its own in both. Every entry names an item core has.
- T5. Whatever line the seat shows for a thing, the Narrator's view of that hero's things carries the same line.
- T6. The Narrator's `place_item`, and `carries` on `place_creature`, refuse an item above common rarity unless the pack lists it. Zoya's amendment (queued, §18) would move the floor from rarity to magic: a common magic thing (a cantrip scroll) also only from the pack's list; §17 question 10.
- T7. A fight's end returns ammunition (A3) unless the party fled. The Mill's and the road's existing fights replay as before.
- T8. A roster saves each character's attunements and the spent charges of what it carries, and a new session restores both (Guardrail 7: the world carries over; Zoya, §18). Otherwise quitting would refill the one-charge wand. Hit Points still start full (protocol §4.15), which is older than this page.

## 6. The factory

The bestiary's, with its lessons kept.

**Every number is checked against the SRD 5.2.1 wiki** in the project's shared files: `dnd-wiki/wiki/equipment/` and `dnd-wiki/wiki/magic-items/`. Nobody types a number from memory. An agent writing an item is given its seed row, its wiki page and one worked item of the same shape.

**The seed** is written by a script, beside the bestiary's `gen_seed.py`: `core/tests/data/srd-5.2.1-equipment.json` from the Equipment pages' tables, and `core/tests/data/srd-5.2.1-magic-items.json` from the export (`dnd-wiki/data/srd-5.2.1-magic-items.json`: type, rarity, attunement) plus what the script reads out of each page: the number of charges, the regain dice, each DC. Attribution in the existing `ATTRIBUTION.md`. Before it merges it is compared once with the 5e-bits numbers beside it (`dnd-wiki/data/5e-database/srd-5.2/equipment.json`, `magic-items.json`). Every disagreement is listed in the PR and its row is held until someone reads the page. 5e-bits is the check, never the source.

**No service fields in registry JSON.** An item's account is its own test file, `core/tests/data/items/<id>.test.json`, never a field in the item (core's loader reads every `.json` under `assets/registries/` as an entry). Ids here are examples:

```json
{
    "source": "wand-of-magic-missiles",
    "clauses": { "Magic Missile, 1 to 3 charges": "action.item.wand_of_magic_missiles", "Regaining Charges": "item.wand_of_magic_missiles" },
    "dropped": {}
}
```

`dropped` names a box from the bestiary's list plus two: `merchant` and `identification`. A plain bucket needs no account: its seed row is its account.

**The brief** is a new section of the fork's `CONTRIBUTING.md`, "Adding an SRD item": the three inputs, rules I1 to I5, and the bestiary's rule for a sentence no part carries: drop it by name or hold the item; never approximate it.

**PROGRESS.md** in the maintainer's format: gear with a rule gets its row in "Equipment"; magic items get a new table, "Magic Items", one row per item or family, with implementation and test links and a note of what is missing. Rule rows go to "Rules Glossary", where New trades writes too; the second to merge rebases and re-pads.

**A rule lands with an item that proves it:** attunement with the Cloak of Protection (a slot) and the Stone of Good Luck (carried); charges with the Pipes of Haunting; casting with the Wand of Magic Missiles and the Circlet of Blasting; the base rule with a +1 Longsword and Mithral chain mail.

## 7. Contract

Goals: (1) a found thing can be worn, wielded, bonded with and used through commands the Narrator already knows how to call; (2) the owner sees what a thing still has in it, and nobody else does; (3) additive within v1 (Rule 2); (4) no new command where an option or an existing command carries it.

**The engine wire.**

| Change | Type | View (Rule 3) |
|---|---|---|
| `equip{actor, item}`, `unequip{actor, item}`: out of combat, or in a fight on the actor's own turn (Stas's answer 6 at the top), the DM's; `cannot_equip` for a thing with no slot | two new commands, one new reason | sent by `dm` only |
| `item_equipped{actor, item}`, `item_unequipped{actor, item}` | new events | public: putting a cloak on is seen |
| `attune{actor, item, end?}`: held on the creature, applied at the end of its next Short Rest (API-94; first written as a field of `short_rest`, which cannot be held before the rest) | new command | sent by `dm` only |
| `attuned{actor, item}`, `attunement_ended{actor, item, reason}`; reasons `attunement_full`, `cannot_attune` | new events, new reasons | owner and DM: a bond is not seen |
| `ItemLine.attunement: "needed" \| "pending" \| "attuned"`, absent for an item that needs none | new optional field | the sheet: owner and DM |
| `ItemLine.charges: {left, max}`, absent for an item without charges | new optional field | the sheet: owner and DM |
| A roll kind for the dawn's regain | new enum value | DM only, as `recharge` is; the owner reads the sheet |
| A roll kind for the last charge, and `item_destroyed{actor, item}` | new enum value, new event | public: the wand crumbles in front of everyone |
| `ammunition_recovered{actor, item, count}`; reason `no_ammunition` on an unavailable attack | new event, new reason | public; the reason as any `unavailable` reason |
| `check.tool` on `request_check` (ladder and scenario checks); `not_carried` when the actor lacks it | new optional field | sent by `dm`; the roll's modifiers stay DM only |
| `Sheet.tools: [{id, name}]`, left out when empty | new optional field | owner and DM |
| `attuned: [item]` on a roster character | new optional field, roster format 2 | DM (`save_roster`) |

`contract/protocol.md` gets: §4.9 a paragraph for `equip` and `unequip`; §4.5 the attunement rules of a rest; §4.3 the tool; §4.15 what the roster keeps; §5 five rows (attunement, charges, tool proficiencies, the two new rolls, the new public events). Fixtures: a found shield and cloak put on; a rest that attunes and one that is refused at four; a wand spent to its last charge with a seed that destroys it; a bow emptied and half the arrows returned; a lock picked with and without the tool. Using an item, a scroll and a thrown flask need no contract change: they are options.

**The seat wire** (`nat20-seat-contract`, its own Rule 1 and Swift types):

| Change | Type |
|---|---|
| `SeatThing.state`: one line of what the thing has in it now (charges, arrows, bonded or not) | new optional field |
| `SeatThing.moves: [{line, says}]`: the buttons a row offers out of a fight, each with the hero's words it sends, as `SeatSearch` does | new optional field |
| The quiet line after a fight for `ammunition_recovered` | a line, no type |

`SeatThingKind` does not grow. A button comes from `moves`, so a new sort of thing needs no change in the app, and every word a button says lives in one file that Vera reads. «Дать…» stays the app's, since it opens the party panel.

## 8. At the table: the hero's own words

Every button sends a sentence and changes nothing by itself (inventory design R10). The Narrator resolves it with a tool. Nothing here asks the Narrator to remember: each fact is on the sheet he is given. A wish to attune is held by the engine as pending on the creature and applied at the next rest the scene offers; the button never makes the Narrator call a rest the scene did not offer (Story-space 11; Zoya, §18).

| The hero says | The Narrator calls | The record after |
|---|---|---|
| «Надеваю плащ.» | `equip` | `item_equipped`; the row moves to «При тебе»; its state says it is not yours yet |
| «На привале хочу свыкнуться с плащом.» | `attune` (pending), then the scene's `short_rest` | `attuned`; the state says it serves you; the Armor Class on the sheet changes |
| «Пускаю в ход жезл.» | the human's `legal_actions`, then `submit` of `use/<item>` with its variant and targets, as for a potion | `action`, the spell's rolls; the state says how many charges are left |
| «Читаю свиток.» | the same, `use/<scroll>` | `action`, `item_used`; the scroll is gone from the pack |
| «Вскрываю замок отмычками.» | `request_check` with `tool` | the roll, with the tool's bonus or without |
| «Бросаю в волков флягу масла.» | in a fight it is the hero's own option, shown as the potion's move is | `action`, the save, the flask gone |

In a fight a thing's action is an option like any other and the fight dock is not changed (inventory design R7). The DM's tools gain `equip`, `unequip`, `attune` and `tool` on the check; his prompt gains the bag's new sentences beside the old ones. An AI player asks the same way, through the Narrator.

## 9. An unknown thing (only if Stas takes it)

The smallest carrier I found needs no core change and hides the id by not having it.

- The pack lays a thing as unknown (`unknown: true` on its entry). The engine then puts a stand-in into the world: a plain item of our overlay with no effect, `unknown_ring`, `unknown_potion`, one per kind, three of each. The DM's state lists each stand-in with the true id. No other view has it.
- The stand-in can be picked up, given, carried and looted like any plain thing. It cannot be attuned or used: it does nothing.
- At the end of a Short Rest every stand-in a participant carries is swapped for the true item, with a public `item_identified`. An earlier swap comes only from an engine outcome (the potion's own sip, an Identify cast) or a pack sentence that names it, never from the Narrator's judgement alone (Guardrail 1; Zoya, §18). A stand-in carries a look the pack writes, so the character has something to see and ask about. The engine's floor is the rest, so the reveal never waits on a model's memory.
- Because the swap comes at a rest's end and attunement needs the true item, learning and bonding take two rests, as the SRD says, with no rule written for it.

It is allowed only for worn things, wands, potions and wondrous things. A magic sword is known: its stand-in could not be swung. The two items whose point is a false face (Potion of Poison, Dust of Sneezing and Choking) land as what they are, with the disguise under `dropped: identification`.

## 10. The lines file

`things/lines.json`, our own words (Rule 7), read by `crates/nat20-table` as `arrivals/lines.json` is. `crates/nat20-table/src/things.rs` keeps the code and loses its lists and its six written lines.

```json
{
  "kinds": { "tool": { "ru": "…", "en": "…" } },
  "things": {
    "cloak_of_protection": {
      "kind": "worn", "rarity": "uncommon",
      "ru": { "name": "…", "acc": "…", "line": "…" },
      "en": { "name": "…", "line": "…" }
    }
  },
  "families": { "plus_1_weapon": { "kind": "weapon", "ru": { "name": "{base} …", "line": "…" }, "en": { "name": "…", "line": "…" } } },
  "states": { "attunement_needed": { "ru": "…", "en": "…" } },
  "moves": { "equip": { "ru": { "line": "…", "says": "…" }, "en": { "line": "…", "says": "…" } } }
}
```

- `kind` is one of: weapon, armour, shield, potion, light, tool, instrument, game, ammunition, focus, worn, wand, scroll, flask, plain. The first five are the seat's kinds; the rest reach the seat as `other`. A thing without a line of its own shows its kind's line; `plain` has none.
- A family names its members by pattern. The Russian name is the base's name with a phrase after it, so no agreement of gender is needed.
- `acc` is the Russian name as a button's sentence needs it («Беру секиру»), written only where it differs.
- `use` names the move that spends a thing or sets it off, for a thing with a use of its own; the test compares it with core.
- `states` are the state lines (§12); counts are said in words.
- `spells` holds the English spell names an id can't spell (Hunter's Mark), for scrolls and wands.
- `rarity` is copied from the registry; the test fails when they differ. T6 reads it.

The test is T4, in the crate that can list the pinned core's registry. It runs two ways. No dead or half-written entry: always. No thing without an entry: printed while the box is open, and failing from the closing pin on. So a pin moved by New trades for its own needs does not go red over a thing that has no name yet.

## 11. Carrier for each owed row

The box lays nothing, but Zoya's board check (§18) found that it opens three owed rows and puts two paid ones at risk on the Wend board. None of them is paid here; each goes to the tier 1 content pack's thread or to the Mill's own PRs.

| Setup | Pay-off | Carrier |
|---|---|---|
| "The made hero's pack by the book" (§1) | owed under 1A | §17 question 9; under 1B the line is struck and nothing is owed |
| The Mill, Scene 4 stair: "a Torch takes a hand" (creation design §5) | owed | `equip` here is out of a fight and has no off hand; the torch in a hand stays with E12 |
| The Mill, Scene 5 cellar lantern, now a target for thrown Oil | owed | E12 (lay the lantern as an item) |
| Snitt's rope (Scenes 4 and 6) | paid today; at risk under 1A | under 1A, one sentence in Scenes 4 and 6 for a rope or Manacles of the hero's own |
| The barrow lights, "the DM never says" (hills deck) | paid today; at risk from Detect Magic | the content pack keeps anything that sees magic away from the barrows until a pack line decides what it shows |

## 12. Player-facing lines (for Vera, alone)

Samples, not final. The PR that lands the file rewrites them on her answer. English after the slash is a plain translation for the read.

You took a cloak off a fallen foe. Its row in your pack has a button:

> Надеть / Put on

You tap it. The row moves under «При тебе» and says:

> Пока чужой. Проведи с ним привал, и он начнёт тебе служить. / Not yours yet. Spend a rest with it, and it will start to serve you.

There is a button under it:

> Свыкнуться на привале / Get used to it at the rest

After the rest the row says:

> Служит тебе. / It serves you.

You already have three such things and try a fourth. The table answers:

> С тобой уже свыклись три вещи: плащ, кольцо, жезл. Отпусти одну на привале, тогда свыкнешься с четвёртой. Отпущенная остаётся у тебя. / Three things are used to you already: the cloak, the ring, the wand. Let one go at a rest, and you can get used to a fourth. The one you let go stays with you.

A wand, on its row:

> Зарядов: три из семи. К рассвету вернётся от двух до семи. / Charges: three of seven. Two to seven come back by dawn.

The same wand, later:

> Остался один заряд. Истратишь последний, и жезл может рассыпаться: один шанс из двадцати. / One charge left. Spend the last, and the wand may crumble: one chance in twenty.

It did. The table prints:

> Жезл треснул и рассыпался в труху. / The wand cracked and crumbled to dust.

Your arrows, on their row, at three moments:

> Стрел: семнадцать. / Arrows: seventeen.
>
> Стрел: три. / Arrows: three.
>
> Стрел нет. Лук молчит. / No arrows. The bow is silent.

After a fight, a quiet line:

> После боя нашлось шесть стрел из девяти выпущенных. / After the fight, six of the nine arrows shot are found.

A scroll your hero cannot read:

> Слова читаются, но заклинание не отзывается: это не твоё ремесло. / The words read, but the spell does not answer: this is not your craft.

A set of lockpicks, for a hero trained with them and for one who is not:

> Ты умеешь ими работать. / You know how to work with them.
>
> Ими ты не владеешь: попробовать можно, но без навыка. / You don't know how to use them: you can try, but without the skill.

Buttons on other rows: «Снять» / Take off, «Взять в руку» / Take in hand, «Пустить в ход» / Use it, «Прочесть» / Read it.

(For the thread, not for Vera: the lines above are the second draft, after Vera's and Zoya's reads of 2026-12-24 (§18); Vera reads them again in the lines PR. «Свыкнуться» is Vera's word for attunement, replacing «сродниться». The count is in words and exact, against the scope's «стрел осталось мало»; §17 question 8.)

## 13. Out

- **The 23 held items** and the three pieces of ground gear, as the scope's §4 says.
- **Rare items:** +2 and +3 of every family, +1 armour. The rule takes any N; only the uncommon files land.
- **Two of the seven need no New trades spell** (its answer, 2026-12-24: Freedom of Movement and Sending are above its levels, Grease waits on zones): Oil of Slipperiness's anointing lands as an item effect and Sending Stones as a narrated action, both in this box; the Oil's pouring waits on zones.
- **Seven items that cast New trades' spells:** Eyes of Charming, Hat of Disguise, Helm of Comprehending Languages, Medallion of Thoughts, Potion of Animal Friendship, Oil of Slipperiness, Sending Stones. They land in PR 13 after those spells, with scrolls for New trades' cantrips and level 1 spells.
- **Wearing in a fight,** and the hand a weapon is in: `equip` is out of combat. It comes when a trace shows a hero who needed to draw a found sword mid-fight.
- **A foe that wears a magic thing and gains from it:** a pack's `carries` gives it as loot only. The pack that wants a goblin in a working cloak asks for it.
- **Two wands of one kind in one game:** they share their charges (decision 0154). A pack that wants two reopens it.
- **A check for the narration judge** on a magic effect told with no `item_used`, `attuned` or charge behind it: proposed when a trace shows the error.
- **The pack's list of what it lays** (the format T6 reads): it lands with the first pack that lays a magic thing, in the studio. Until then T6 refuses every item above common.
- **Buying, selling, crafting, mounts, food, lodging:** the scope's.

## 14. PRs

`<id>` is the row id Yan files. Core PRs branch off `master` and merge with a merge commit. One table pin PR is open at a time across this box and New trades; a pin PR pins `master`'s head and lists every core PR between the two revs.

**Core: rules (serial).**

| PR | Branch | Lands | Waits on | Lowest layer |
|---|---|---|---|---|
| 1 | `core/things-<id>-starting-gear` | The equipment seed, its script and the numbers test; the 19 weapons (the words `ammunition` and `loading` parse, no rule), Padded Armor, Ring Mail, the five kinds of ammunition, the foci, the seven packs and what they hold (U1), the 26 tools and their variants as items, tool proficiency as a type a class can grant (P1); the four backgrounds' own gear and tools; the brief | scope and design accepted | core test |
| 2 | `core/things-<id>-tool-checks` | P2 | 1 | core test |
| 3 | `core/things-<id>-weapon-properties` | A1 to A4, H1, L1 | 1, the upstream sync | core test |
| 4 | `core/things-<id>-thrown-and-used-gear` | F1, F2, K1; Antitoxin, Basic Poison, Manacles (narrated), Candle, Bullseye Lantern, Tinderbox | 1 | core test |
| 5 | `core/things-<id>-magic-base-and-bonus` | The magic-item seed; M1, M2; the +1 weapon, shield and ammunition; Adamantine and Mithral Armor | 3 | core test |
| 6 | `core/things-<id>-attunement` | At1 to At5, W1; Cloak of Protection, Stone of Good Luck | 5 | core test |
| 7 | `core/things-<id>-charges` | Ch1 to Ch4; Pipes of Haunting | 6 | core test |
| 8 | `core/things-<id>-cast-from-an-item` | Cs1, Sc1; Wand of Magic Missiles, Circlet of Blasting, the Spell Scroll family for the cantrips and level 1 spells on `master` | 7 | core test |

**Core: items (serial among themselves, beside the rules).**

| PR | Branch | Lands | Waits on | Lowest layer |
|---|---|---|---|---|
| 9 | `core/things-<id>-gear-shelf` | The rest of the adventuring gear, as items | 1 | core test |
| 10 | `core/things-<id>-items-worn-and-carried` | The data items that work while worn or carried; Weapon of Warning, Wand of the War Mage | 6 | core test |
| 11 | `core/things-<id>-items-used` | The data items with an action: potions, dusts, the Javelin of Lightning, Gem of Brightness, Philter of Love, Lantern of Revealing | 8 | core test |
| 12 | `core/things-<id>-items-narrated` | The narrated items (N1); the Wand of Magic Detection casts through Cs1 | 8 | core test |
| 13 | `core/things-<id>-items-new-trades-spells` | The seven of §13 and the scrolls for New trades' spells | 8, New trades' spells | core test |

**The table, the studio and the app (serial).**

| PR | Branch | Lands | Waits on | Lowest layer |
|---|---|---|---|---|
| 14 | `table/things-<id>-equip-and-unequip` | §7's two commands and events under Rule 1, the fixture, the DM's two tools (T1). Needs no new core | design accepted | fixture replay, no model |
| 15 | `table/things-<id>-pin-starting-gear` | The pin after PR 1 | 1 | table test |
| 16 | `table/things-<id>-lines-file` | `things/lines.json` with what the pin holds, the six code lines moved, T4's first half, T5; Vera's read of the lines so far | 15 | table test; a person (Vera) |
| 17 | `studio: Arrows for the archers`, then its lock bump here | Arrows in the fighter template's bow set (nat20-studio), then `content.lock` | 15 | the `hero_templates` test |
| 18 | `table/things-<id>-pin-rules` | The pin after PRs 2 to 8; T7's replay of the Mill's and the road's fights | 2 to 8, 17 | table test |
| 19 | `table/things-<id>-tool-checks` | `check.tool`, `Sheet.tools`, the fixture | 18 | fixture replay |
| 20 | `table/things-<id>-item-state` | The `attune` command, `ItemLine.attunement` and `charges`, the two rolls, `item_destroyed`, `ammunition_recovered`, the roster (T2, T3, T7, T8) | 18 | fixture replay, the visibility scan |
| 21 | `table/things-<id>-seat-and-narrator` | The seat wire's `state` and `moves`, the quiet line, the DM's tools and prompt for §8, T6 | 19, 20 | table test, seat fixtures |
| 22 | `app: The bag's state lines and moves` (nat20-app) | Rows show `state` and a button per move, on top of CON-59 | 21, CON-59 | snapshot test, light and dark, against the canvas page Carry |
| 23 | `table/things-<id>-pin-close` | The closing pin; T4 failing on a thing without an entry; every remaining name and line; Vera's read quoted | 9 to 13, 21 | table test; a person (Vera) |
| 24 | `table/things-<id>-unknown-things` | §9, only if Stas takes it; not an exit row | 23 | fixture replay |

24 PRs: 13 core, 9 table, one studio PR with its lock bump, one app. The count and the price are Yan's. First to cut if the box runs long: PR 24, then L1, then the Manacles.

## 15. Risks

1. **Charges kept by item id is a simplification a player could catch.** Two wands of one kind share a count. Cheapest test: PR 7's first commit is Ch1's test alone, with a wand that changes hands twice; and a test that states the sharing, so nobody finds it by surprise.
2. **Casting a registry spell with the item's numbers may not be data.** If an item's action cannot name a spell and override its DC, PR 8 grows from JSON to engine code. Cheapest test: PR 8's first commit is the Circlet of Blasting's Scorching Ray at +5 from a hero with no spellcasting.
3. **The Ammunition rule silences a bow somewhere we did not look.** Cheapest test: T7's replay of every recorded fight on the pin of PR 18, before anything else is built on it.
4. **Things nobody finds.** The box is stock. Its first reader is a pack, and no pack is in the plan. That is the scope's call and Stas's; I name it because a consequence the player cannot see did not happen.
5. **The gear shelf is 100 files nobody opens.** Cheapest guard: PR 9 is JSON and seed rows only, by rule I1, and can be dropped to starting equipment alone without touching any other PR.

## 16. Exit rows

The scope's seven, refined, and two more. Each names its lowest layer (decision 0080). None needs a model or a run.

1. Every rule in §5's first two tables has a core test, and every clause left out is a note in PROGRESS.md: core test, no model.
2. Every landed thing has its registry file and passes I2 against its seed row; every magic item and every gear with a rule passes I3: core test, no model.
3. Every seed row is landed or held with its box (I5); every family is complete (I4). The closing PR reports "landed n, held m": core test, no model.
4. The table pins a core rev that holds them all, and T4 passes both ways: table test, no model.
5. A found shield and cloak are put on, a rest attunes, a fourth attunement is refused, a wand is spent to its last charge, a bow is emptied and half its arrows return, a lock is picked with the tool: each a fixture that replays (T1, T2, T7): table test, no model.
6. Attunement, charges and tool proficiencies reach the owner's sheet and the DM's and no other view (T3): the visibility scan, no model.
7. The Mill's and the road's recorded fights replay unchanged on the closing pin (A2, T7): table test, no model.
8. The app shows a thing's state and its buttons: app snapshot test, light and dark, against the canvas page Carry.
9. Vera reads every new line, state and button word; her answer is quoted in PR 23: a person (Vera's fallback in a cloud thread).

Recommended, as the scope has it: Stas tries a cloak, a wand and a bow in a test scene on the iPhone, in his own words.

## 17. Decisions for Stas

Mine first, then my view on the scope's five.

1. **This page stands on a scope that is Proposed.** My procedure says to stop until a scope is accepted; the thread asked for both drafts on one branch. Recommendation: read the scope first; where your answers to its §8 differ, the lines below say what changes here.
2. **An item's charges are kept per item id, not per item (decision 0154)?** Recommendation: yes. Core has no item instances, and building them touches the inventory code the upstream sync is rewriting. Cost to the player: two wands of one kind would share their charges; no pack has two.
3. **`equip` and `unequip` in this box?** Recommendation: yes. Without them a found sword, shield or cloak stays in the pack for good. Cost: one table PR, no core.
4. **The cuts of §2: no Loading rule, no bonus on armour, no Tinderbox needed, a line only for a thing that does something, no new body slots?** Recommendation: yes to all five. Each is a record nobody reads at levels 1 to 4.
5. **Arrows: stat-block creatures never run out; half come back by themselves when the party holds the field; magic arrows do not come back?** Recommendation: yes. Picking arrows up has no wrong answer, so offering it as a choice would be a corridor.
6. **Buttons' words come from the seat (`SeatThing.moves`), not from the app?** Recommendation: yes. A new sort of thing then needs no app change, and Vera reads one file. Cost: CON-59 draws buttons from data for everything but «Дать…».
7. **Rules I follow where CLAUDE.md is silent; say no to any.** (a) The seeds and the accounts live under `core/tests/data/`, as the bestiary's. (b) Attunement ends at a rest the item is not carried through; this stands in for the SRD's 100 feet for 24 hours. (c) A magic item core has no slot for works while carried. (d) The four existing backgrounds' gear and tools are this box's; `backgrounds/` is in neither thread's list. (e) A family's members are files written by a script, one per base, not a rule in the registry loader. (f) Charges are not saved in a roster.
8. **Counts in words, exact.** The scope says the sheet never gives a number («стрел осталось мало»). Recommendation: the exact count, in words, as the bag's design asks for potions («два», inventory design R2). The player asks «Сколько у меня стрел?»; "few" does not tell them whether the next fight is covered. Vera reads both.

9. **The made hero's pack: the SRD's whole pack (Zoya's 1A) or the lights-only lists of today (1B)?** Recommendation: 1B, as Zoya keeps it. The whole Explorer's Pack brings a rope that unpays Snitt's rope in the Mill and ten days of rations beside the wagon's, and nothing reads either. The packs still land as data (PR 9) for the writers and the content pack.
10. **May the Narrator lay a common magic thing (a cantrip scroll) anywhere, or only from the pack's list, like the uncommon?** Recommendation: only from the list (Zoya's queued amendment). A Potion of Healing, which is gear, stays his to lay where the story has one.

The scope's §8:

- **Question 1, new engine rules and v1.0. Answered by Stas on 2026-12-24: all of tier 1 is in v1.0.** The 23 held items land with their boxes; nothing here changes. My view had been the narrower one (only rules already on the road); the cuts of question 4 above stand on their own reason, a record nobody reads at levels 1 to 4.
- **Question 2, when a hero learns what a thing is. Refine.** The SRD rule for every magic item makes each find wait two rests before it works, and hides an id on six surfaces. Take the mystery where a writer wants one: a thing is known when found unless the pack lays it as unknown, and then a rest reveals it (§9). Cost: PR 24, table only, cut first if the box runs long. If you take the SRD rule for all: §9 with `unknown` as the default for every magic item, and PR 24 becomes an exit row.
- **Question 3, counting arrows. Agree, with question 5 and question 8 above,** and the studio's arrows first (PR 17).
- **Question 4, all 81 and 26. Agree,** as data in a PR of its own (PR 9), with a name for each and a line for few (§2 item 8).
- **Question 5, where the Narrator may lay a magic thing. Agree on the rule, change the carrier.** A check that the scene's text names the item is a string match across two languages. The pack lists what it lays, as it lists `carries`, and the Narrator's tool takes an uncommon thing only from that list (T6). Until a pack has such a list, every uncommon thing is refused.

## 18. Zoya and Vera

Both read on 2026-12-24. Zoya read the board of `wend` with this draft among her files; Vera read §12's first draft alone, from the cloud thread's `vera` agent. What each changed is folded in above: §11, §12, T6, T8, §8, §9, §17 questions 9 and 10.

**Zoya (board check, summary of her page; full page in the PR thread).** The design opens three owed rows and puts two paid ones at risk (§11). Against the bible: the arrows line had the table act for the hero (Guardrail 8), the scroll line said the hero cannot read while every one of the four reads (lore, "Reading and papers"), the lockpicks line asserted the hero's past, a thing that "takes you" gives magic a will (World 2), an early reveal by the Narrator's say-so breaks Guardrail 1, unsaved charges break Guardrail 7, a wish to attune must not make the Narrator call an unoffered rest (Story-space 11), and T6's floor is rarity, not magic (amendment queued: "The Narrator lays down only what the scene's story has there, and a magic thing only from the pack's own list"). For the content pack: magic arrives from off the map as a trace of a change and somebody wants it; every laid thing is a board row; nothing that sees magic reaches the barrow lights; an unknown thing needs a pack-written look; Holy Water stays away from the Lodger; the Philter's telling says what the engine did, never what the hero feels. Her choice: 1B.

**Vera (verbatim, sections 3 to 5 and the two asks):**

> **3. Where I became a passenger.** Nowhere in this text. The one place I would have started pressing blindly is the fourth item: I wouldn't know which of my three to "let go", or whether letting go means throwing it away. If letting go destroys the thing, I would feel cheated, the same way I would about lost progress.
>
> **4. Where it got dull.** Nothing dragged. Every line is short. I read "четвёртая тебя примет" twice to work out who takes whom. What made me smile: "Стрел нет. Лук молчит." The silent bow is lovely and true. "Буквы не складываются в слова" also made me smile, gently, because it is exactly how a foreign alphabet feels. "Пока чужой" is good too, a cloak that still smells of its owner.
>
> **5. Where I stopped believing.** "Жезл рассыпался в пепел": ash comes from fire. A wand that crumbles without fire turns to dust or splinters, or it cracks. "четвёртая тебя примет": the inversion breaks the logic. I'm the one choosing and putting the thing on, and suddenly the thing has the say. "Служит тебе" right after "начнёт тебе служить" and "что служат тебе": "serve" three times in a few lines.
>
> **The arrows.** «Стрел: три.» tells me more. I can count, and three makes me tense up on my own. «Стрел осталось мало» does my feeling for me and tells me no number.
>
> **The button.** I would use «Свыкнуться на привале»: I get used to the thing and it gets used to me, with no blood kinship. Second choice is «Обжить на привале».

Her other asks, answered in the second draft: which three things serve (the line names them), whether letting go destroys it (it stays with you), how much comes back by dawn and how likely the crumble is (said), six out of how many (said). Still open for the lines PR: «Пока чужой» and «Служит тебе» keep the "serve" word once; whether «Взять в руку» and «Пустить в ход» need both to stand on a wand's row.

## Open questions

1. Does a change of scene rebuild the engine's world? Ch1 needs the charge counts carried as the party is.
2. Can an item's action cast a registry spell with its own DC and attack bonus as data (risk 2)?
3. Does core's light have a cone? If not, the Bullseye Lantern is held, not approximated.
4. Does time cost anything at this table between fights? If a rest is free, "which rest for which thing" is not a choice, and attunement is bookkeeping only.
5. The scope counts 9 other tools. The Gaming Set has 4 variants and the Musical Instrument 10, each its own item and proficiency. The count is Yan's.

## Sources

- `docs/scope/things-scope.md`; `tasks/things/milestone.md`; `tasks/own-hero/CON-58.md`, `CON-59.md`; `tasks/backlog/API-69.md`; CLAUDE.md Rules 1 to 8; decisions 0037, 0057, 0069, 0080, 0114, 0132.
- `docs/design/srd-bestiary-design.md` and `docs/scope/srd-bestiary-scope.md`, as the format and for the factory's lessons.
- nat20-app `docs/inventory-design.md` (variant C, R7, R10).
- The recount `srd-coverage/things-magic-items-recount-2026-12-24.csv` and the SRD 5.2.1 wiki `dnd-wiki/wiki/equipment/` (`weapons.md`, `tools.md`, `adventuring-gear.md`, `magic-items.md`), `wiki/magic-items/`, `wiki/rules/` (`activating-a-magic-item.md`, `magic-item-rarity.md`) in the project's shared files.
- Fork `master` 94782d6: `core/src/components/items/` (`inventory.rs`, `item.rs`, `consumable.rs`, `equipment/weapon.rs`, `equipment.rs`, `slots.rs`), `core/src/components/resource.rs`, `core/src/systems/inventory.rs`, `core/src/registry/serialize/effect.rs`, `assets/registries/items/`, `actions/items/`, `effects/item/`, `backgrounds/`, `docs/PROGRESS.md`, `CONTRIBUTING.md`, `core/tests/data/`.
- This repo: `contract/protocol.md` §4.5, §4.8, §4.9, §4.15, §4.19, §5; `crates/nat20-api-contract/src/state.rs` (`ItemLine`, `Sheet`, `GroundItem`); `crates/nat20-seat-contract/src/table.rs` (`SeatThing`); `crates/nat20-api-server/src/adapter/sheet.rs`, `pregen.rs`; `crates/nat20-table/src/things.rs`, `ru/options.json`, `tools.rs`, `agents/dm.rs`; `arrivals/lines.json`.
- nat20-studio bd76b5a: `characters/templates/fighter.json`.
