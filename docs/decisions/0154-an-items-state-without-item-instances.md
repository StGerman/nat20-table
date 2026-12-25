# 0154. An item's state is kept without item instances: charges by item id, attunement on the creature

- **Status:** Proposed
- **Date:** 2026-12-24
- **Decided by:** Stas, in the Things thread on 2026-12-24: first A (16:48Z, «Заряды считаются по экземплярам»), then parked to v2 (16:59Z, «давай запаркуем … оставь до v2 там нужнее»), so C stands for v1.0; accepted with his `/lgtm` on the PR that brings it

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

C for v1.0; A, item instances, is what Stas wants and is parked for v2, where it is needed more. C keeps every count right in every case the table can reach today, changes none of the inventory code the upstream sync is rewriting, and its one wrong case (two of a kind) is visible, harmless and absent from every pack.

## Consequences

- Core gains a count of spent charges per item id, a charge cost on an item's action, a dawn regain by dice with a roll id, and the last-charge roll (design rules Ch1 to Ch4); and a creature's attunements (At1 to At5).
- A test states the sharing outright, so nobody finds it by surprise: two wands of one kind, one count.
- The writers' rule until this is revisited: one of each charged item per game.
- A Healer's Kit is ten uses in the pack, not an item with charges, so two kits in one party are twenty uses.
- The roster saves the spent counts beside the attunements, and a new session restores both (design T8, after Zoya's read: the world carries over).
- An unknown thing, if built, lives in the adapter and our overlay, not in core.
- Rows follow from `docs/design/things-design.md` §14 (PRs 6, 7 and 24); the ids are Yan's.

## Revisit when

- v2: Stas wants item instances (option A) then. Move the count and the attunement onto the instance and drop the world's.

- Upstream adds item instances to core: move the count onto the instance and drop the world's.
- A pack wants two of one charged item in one game.
- A trace shows a player noticing that two items share charges, or that an attunement did not end when another hero bonded with the same thing.

## Sources

- `docs/design/things-design.md` §3 (Records), §4 question 1, §5 (rules At1 to At5, Ch1 to Ch4), §9, §15 risk 1.
- `docs/scope/things-scope.md` §3 item 4, §7 question 1.
- Fork `StGerman/nat20` `master` 94782d6: `core/src/components/items/inventory.rs`, `core/src/systems/inventory.rs`, `core/src/components/resource.rs`, `core/src/registry/serialize/effect.rs`.
- SRD 5.2.1, "Magic Items": Attunement, Charges, "The Next Dawn" (`dnd-wiki/wiki/equipment/magic-items.md`, `wiki/rules/activating-a-magic-item.md`, `the-next-dawn.md`).
