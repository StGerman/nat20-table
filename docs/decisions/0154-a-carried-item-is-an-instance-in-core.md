# 0154. A carried item is an instance in core, with its own charges and attunement

- **Status:** Proposed
- **Date:** 2026-12-24
- **Decided by:** Stas, in the Things thread on 2026-12-24 (16:48Z, «Заряды считаются по экземплярам»), picking A over Lev's C; accepted with his `/lgtm` on the PR that brings it

## Context

The Things milestone lands magic items for heroes of levels 1 to 4. Three of their rules are facts about one particular item: how many charges it has left, who is attuned to it, and, if Stas takes identification, whether it is still unknown.

Core has no particular items. Checked on fork `master` 94782d6:

- An inventory is a list of registry ids (`Inventory { items: Vec<ItemId> }`, `core/src/components/items/inventory.rs`). Two copies of an item are the same id twice.
- An item on the ground is an id and a position (`WorldItem`). `systems::inventory::take`, the one way an item leaves a creature, returns ids.
- A worn item's effect can already grant a resource and an action in registry JSON. But `ResourceBudget::remove_uses` drops the uses when the effect ends, and granting it again brings them back full (`core/src/components/resource.rs`). A wand built this way refills when it is taken off and put on, or handed to a friend.
- An upstream sync of `master` is in flight, and it rewrites the inventory functions in `systems/inventory.rs`.

Seven charged items land in this box, each uncommon. No pack lays any of them yet. Attunement is asked for by 21 of the 56 landing items.

## Options

### A. Item instances in core

Each carried item becomes an instance with its own state: charges left, attuned to whom, known or not.

- Pro: it is what the SRD describes. Two wands of one kind each keep their own count. "Another creature attunes to the item" can be told.
- Con: it changes `Inventory`, `Loadout`, `WorldItem`, `take`, `drop_item`, `pick_up`, `equip` and every caller in the adapter (`give`, `steal`, `loot`, the sheet, the roster, the pregen loader). That is the code the upstream sync is rewriting, so every later sync conflicts in it.
- Con: the largest change of the milestone, for seven items no pack lays.

### B. The state rides on the holder

Charges are a resource on whoever holds the item, granted by the item's effect, as core can do today in JSON.

- Pro: no new code for the count. The sheet, `legal_actions` and the rest's recharge already read a creature's resources.
- Con: the count is the holder's, not the wand's. Handing the wand to a friend gives them a full one. Closing that means carrying the spent count through every transfer and onto the ground, which is option A's change in a smaller coat.
- Con: a goblin that fired the wand four times and dropped it leaves a full wand behind.

### C. Charges by item id in the world; attunement on the creature; an unknown thing as a stand-in item

- Charges spent are one number per item id, kept in the world for the whole game. An item's action states a charge cost; the engine checks and spends against that number. At dawn each item that regains charges rolls its dice.
- Attunement is a set of item ids on the creature, at most three. It is a fact about the creature and the item kind, so it needs no instance.
- If identification is taken: the true item is not in the world until it is revealed. A plain stand-in from our overlay is, and the adapter keeps which stand-in is which for the DM's view only.
- Things that simply run out (arrows, flasks, a Healer's Kit's ten uses) are counted as copies in the pack, which core already does.

- Pro: nothing in `Inventory`, `WorldItem` or `take` changes. `give`, `drop`, `pick_up` and `loot` keep the charges right with no code, because the count never moved.
- Pro: what was done to a wand comes back to whoever holds it next. The party that loots the shaman's wand gets it with the charges the shaman left.
- Pro: one small core change (the count, the cost, the dawn roll, the last-charge roll) and one component.
- Con: two copies of one charged item in one game share their charges. No pack has two today.
- Con: "another creature attunes to the item" cannot end the first attunement, since the two copies cannot be told apart. The first holder's attunement ends at their next rest without the item instead.

## Decision

A. Each carried item is an instance with its own state: charges left, who is attuned to it, known or not. Lev had proposed C, for its smaller change; Stas chose A, so two wands of one kind keep their own counts and an attunement belongs to one particular cloak, as the SRD says.

## Consequences

- Core gains an item instance: an id of its own beside the registry id, carried through `Inventory`, `Loadout`, `WorldItem`, `take`, `drop`, `pick_up`, `give`, `steal` and `loot`. It lands as its own core PR, before attunement and charges, on `master` after the upstream sync (core #180), and it is the first thing the fork's next sync may conflict in: the sync PR keeps our instance and says so.
- The engine wire keeps registry ids where it names a kind of thing (an option `use/<item>`, a ledger line) and gains an instance handle where it names one particular thing (the sheet's `ItemLine`, `ground_items`, `give` and `loot` of one charged item); the contract change and its fixtures come in the table PR after the pin (Rule 1).
- Charges spent and attunement live on the instance: a charge cost on an item's action, a dawn regain by dice with a roll id, and the last-charge roll (design rules Ch1 to Ch4); at most three attuned instances per creature (At1 to At5). Another creature attuning to the instance ends the first holder's attunement.
- Things that simply run out (a Healer's Kit's ten uses) stay counted as copies in the pack.
- The roster saves each carried instance with its charges and attunement, and a new session restores them (design T8).
- An unknown thing is an instance whose true item the DM's view shows and the others' do not; it needs no stand-in item.
- Rows follow from `docs/design/things-design.md` §14 as amended by its "Stas's answers" section; the ids are Yan's.

## Revisit when

- Upstream adds item instances of its own to core: move ours onto theirs at that sync.
- The instance handle on the wire proves heavier for the Narrator than a registry id (a trace where he names the wrong one of two).

## Sources

- `docs/design/things-design.md` §3 (Records), §4 question 1, §5 (rules At1 to At5, Ch1 to Ch4), §9, §15 risk 1.
- `docs/scope/things-scope.md` §3 item 4, §7 question 1.
- Fork `StGerman/nat20` `master` 94782d6: `core/src/components/items/inventory.rs`, `core/src/systems/inventory.rs`, `core/src/components/resource.rs`, `core/src/registry/serialize/effect.rs`.
- SRD 5.2.1, "Magic Items": Attunement, Charges, "The Next Dawn" (`dnd-wiki/wiki/equipment/magic-items.md`, `wiki/rules/activating-a-magic-item.md`, `the-next-dawn.md`).
