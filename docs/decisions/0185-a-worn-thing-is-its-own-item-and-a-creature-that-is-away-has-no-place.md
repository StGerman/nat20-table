# 0185. A worn thing is an item of its own, and a creature that is away has no place in a player's view

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** Stas, 2027-01-02, by his answers to the scope's three questions (`docs/scope/long-tail-scope.md` §9), on Lev's recommendation in the long tail design (`/lev design long-tail`). He was not asked about 1C, 2B and 3A one by one

## Context

The long tail brings three rules that need a choice with real alternatives.

**Wear.** A Gray Ooze, a Black Pudding and a Rust Monster take 1 at a time from a nonmagical weapon's attack rolls or from the Armor Class armour gives, until the thing is destroyed; Mending removes it (SRD 5.2.1). That is a fact about one particular sword. Checked on fork `master` 4eb1188 and main 3e9ba2d:

- Core has no particular items. A pack is `Inventory { items: Vec<ItemId> }`, a slot of the `Loadout` holds an `ItemId`, and an item on the ground is `WorldItem { item }`. The type called `ItemInstance` is a registry definition, not a copy.
- Charges are one count per item id for the whole game (decision 0154, option C). Item instances are parked for v2 there.
- A magic weapon is already an item of its own that names what it was made from: `longsword_plus_1` has `base: longsword`, and a generator writes 98 such files.
- `systems::inventory::take`, the one way an item leaves a creature, returns ids. The roster saves `equipment` by id.
- Two heroes with the same sword or the same armour is an ordinary company.

**Away.** The Phase Spider steps to the Ethereal Plane and back as a Bonus Action. Today a player's view of a creature, `CreatureObserved`, always has `position_ft`: even an Invisible creature's place is sent, and only the condition is left out. This is the first creature whose place a player must not have (Rule 3: hidden data has no field in a player's type). The scope asks that the map say it is gone, not lost.

**A phantasm.** Phantasmal Force makes something only its target perceives. Marks (decision 0171) are seen by everyone in the scene. No tier 1 stat block casts the spell. The content pack plans one caster for it (MAP-78), and that one does not aim it at the party, so its target is never a hero.

## Options

### 1A. Item instances in core
- Pro: it is what the SRD describes, and what Stas wants in the end.
- Con: parked for v2 by decision 0154, for the cost named there: `Inventory`, `Loadout`, `WorldItem`, `take` and every caller.

### 1B. A count kept by holder and item id, moved with the thing
- Pro: no new items in the registry.
- Con: every transfer must carry the count: give, steal, loot, drop, pick up, unequip, the roster. `take` returns ids, so its signature and its callers change. Decision 0154 turned this down as "option A's change in a smaller coat".
- Con: with two daggers in one pack, a rule must say which one leaves.

### 1C. A worn thing is an item of its own
`longsword_worn_2` names the Longsword it was made from and its step, and restates its numbers with the penalty. A generator writes the family: about 230 files, four steps for each of 48 plain weapons and the steps of twelve suits of armour.
- Pro: the pack, the slots, the ground, give, loot and the roster carry wear with no change, because the worn thing is an id like any other. Nobody washes it off by handing it round.
- Pro: two copies differ, which charges by item id cannot do.
- Pro: a writer can lay a worn sword in a scene with no new format.
- Con: about 230 generated files in core.
- Con: whatever reads a thing by its exact id (its name, its line, its picture) must go through the item it was made from.
- Con: wearing swaps the id in a slot, so an effect that names the thing (Heat Metal) must follow the swap.

### 1D. One count per item id, as charges are
- Pro: the smallest change.
- Con: wrong in a case every company reaches: Bren's chain mail is hit, and Torva's gets worse.

### 2A. It leaves every player list; only events say so
- Pro: no new type.
- Con: a phone that joins while it is away sees no spider and a fight that will not end. That is "lost".

### 2B. A list of its own, `away`, whose type has no position
The creature leaves `creatures` and is listed under `away` with its handle, name, side and health band. It keeps its place in the turn order. The DM's view keeps everything.
- Pro: the place is not hidden by a rule; the type cannot hold it (Rule 3).
- Pro: the state alone says it is away and that its turn still comes.
- Con: a new list, and the seat and the app must draw it.

### 2C. It stays in `creatures` at the place it was last seen, with a flag
- Pro: no new list.
- Con: it moves while it is away, so the place shown is false, and a client that misses the flag offers it as a target.

### 2D. As an Invisible creature is today: unseen, place sent
- Pro: nothing to build.
- Con: the player knows where it will come back, which is the whole of this monster.

### 3A. A phantasm has no mark
The engine keeps the save, the place it was made, the damage each turn and the Study that ends it. No map shows it. The caster's sheet names the spell they hold.
- Pro: "only the target perceives it" is met by there being nothing to see, with no new visibility rule.
- Con: the caster's player does not see their phantasm on the map. The caster's sheet says where it is, because it hurts only a target inside it or within 5 feet, and the engine keeps that place.

### 3B. A mark one viewer sees
- Pro: the picture on the map, and a hero aimed at by a foe's phantasm would read it as real.
- Con: the first mark filtered by viewer, for a case that one planned caster can avoid.

## Decision

1C, 2B and 3A. A worn thing as its own item is the only option that is right for two copies and changes none of the code that moves things. A list whose type has no position keeps the spider's place out of a player's view by structure and still says that it is away. A phantasm without a mark is the smallest true picture of something one creature sees.

## Consequences

- Core gains the worn family and its generator, and the rules that add a step, destroy a thing and mend one (design W1 to W4). Mending is offered out of a fight only.
- The sheet's line for a thing gains `wear`; the events `item_worn` and `item_mended` name the item it was made from.
- The state gains `away`, and the events `went_away` and `came_back`. `SeatPositions` gains `away`, so the seat's hash changes.
- Writers may place a worn thing by its id.
- When item instances come (v2), the step moves onto the instance and the family's files are deleted.
- Rows follow from `docs/design/long-tail-design.md` §10; the ids are Yan's.

## Revisit when

- Item instances land in core, ours or upstream's.
- A creature that a player owns can be away (Blink, Etherealness): the owner's view then needs its own answer.
- A creature that casts Phantasmal Force at a hero enters the content: 3B.
- A trace shows a player who took a creature that was away for dead or fled.

## Sources

- `docs/design/long-tail-design.md` §3.1, §3.4, §3.7, §6.
- `docs/scope/long-tail-scope.md` §3, §5, §6 rows 3 and 4.
- Decisions 0154 (an item's state without item instances) and 0171 (an illusion has a place).
- Fork `StGerman/nat20` `master` 4eb1188: `core/src/components/items/inventory.rs`, `core/src/components/items/equipment/loadout.rs`, `core/src/entities/item.rs`, `core/src/systems/inventory.rs`, `assets/registries/items/magic/`, `core/tests/data/gen_magic_families.py`.
- nat20-table main 3e9ba2d: `crates/nat20-api-server/src/projection.rs` (`observed`), `contract/protocol.md` §5.
- SRD 5.2.1: Gray Ooze, Black Pudding, Rust Monster, Phase Spider, Mending, Phantasmal Force.
