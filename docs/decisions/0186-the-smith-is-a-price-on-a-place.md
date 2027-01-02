# 0186. The smith is a price on a place, as the inn is

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** Stas, 2027-01-02: that there is a smith in v1 (thread, 09:49Z: «Делаем кузнеца в v1»), and then his design, with plain weapons and armor for sale (card, 10:19Z: «Чинит и продаёт»), on Lev's recommendation in `docs/design/smith-design.md` (`/lev design smith`)

## Context

The long tail brings gear that wears (decision 0185, 1C: a worn thing is an item id of its own). Mending takes the wear off, and no companion knows it. Stas chose a smith who mends for coin, in v1. Checked on table main 0bb5b86b and studio main 93b4807:

- The world has one paid service. A place in `map.json` may carry `inn_cp`; `rest_night{where:"inn"}` charges each party member through a `ledger` entry, reason `inn`, to `world` (protocol §4.12). The price reaches a player in `PlaceKnown`, for discovered places only.
- `give` moves coin between two creatures and ties it to nothing else (§4.9). Ledger reasons are a closed set.
- No command takes wear off a thing except the spell. The Narrator cannot swap an item id.
- Two packs start a campaign (*Fair in Wend*, *The Way Back*). Five are site sessions (decision 0075): the engine knows their place, their clock does not move, and no view carries places.
- The people of Wend (`worlds/wend/npcs.json`) have no smith. Zeyna never sells for coin.
- Shops, buying and selling are the merchant milestone's (`docs/scope/things-scope.md` §4).
- The SRD 5.2.1 has no price for a repair. Its skilled hireling is 2 GP a day, which the escort's wage already uses (decision 0058).

## Options

### A. No command: a smith who knows Mending, paid by `give`
The smith is a creature with the cantrip. The Narrator takes the coin with `give` and has him cast.
- Pro: no contract change.
- Con: the Narrator names the price, and nothing ties the coin to the mending: he can mend for nothing, or take the coin and forget the spell. A model asked for a number it was not given invents one.
- Con: it works only with the smith's creature in the scene, within 5 feet.

### B. A price on the place, beside `inn_cp`
`smith_cp` in `map.json`, and optionally who keeps the forge. `mend{actor, item}` checks, charges the owner to `world` and mends through core, in one step; an hour passes.
- Pro: the price is a writer's, seen by a player where the inn's is, and never an argument of a command or a tool.
- Pro: it stands on what the inn built: the place's views, the payment to `world`, the refusal for a short purse.
- Pro: the smith need not be a creature in the scene; the Narrator tells him from his entry.
- Con: a second field of the same kind on a place. A third would ask for a list.
- Con: the coin goes to `world`, so the smith's own purse never grows.

### C. A price on the person
`npcs.json` gains a price on the smith's entry; `mend{actor, item, by}` needs his creature within 5 feet, and the coin goes to his purse.
- Pro: who knows of him, and whether he lives, are already kept for each person.
- Con: he must be placed: an anchor in each pack's scene of that place, a free spot, a mention. Each is a way for the forge to be shut with nobody having chosen it.
- Con: the price would reach a player through a person's view, which has no such field.

### D. A list of services on a place, the inn among them
- Pro: the third service needs no new field.
- Con: the inn and the smith share only a price and a payment to `world`, which is one function today. What each does (a night's rest and food; an item put right) stays its own code, so the list saves nothing now.
- Con: the merchant milestone will shape what a shop is. A frame built before it is a guess.

### E. The merchant milestone's shop, brought forward
- Pro: buying a new sword comes with it.
- Con: goods, stock, prices and selling, for three monsters.

## Decision

B. It is the only option where the price is the world's and the payment and the mending are one act, and it adds no new kind of thing: a second fee beside the inn's. Where the place names its keeper, a forge whose keeper the party killed is shut, read from the deed the engine already writes.

## Consequences

- `Place` gains `smith_cp` and `smith`; `PlaceDm` and `PlaceKnown` gain `smith_cp`; a new command `mend`, a ledger reason `repair`, and the refusals `no_smith` and `not_worn`. All additive.
- Core's mending must be callable without the spell (the long tail's C1), so the rule stays in core (Rule 5).
- The smith works in a campaign only. A pack played at a site has none; its wear travels in the roster.
- Wendford gets the forge, and Zoya drafts its smith (design §10).
- The smith also sells a plain replacement for a destroyed thing, at its SRD price (design §14): `buy{actor, item}`, to `world`, reason `trade`. No stock, no selling to him; the rest of the shop stays the merchant milestone's.
- Rows: API-137, CON-164, MAP-117 and API-138 (design §11).

## Revisit when

- A third paid service at a place is asked for: option D.
- A pack played at a site places a creature that wears gear down.
- The merchant milestone opens: the forge becomes one of its shops, or stays beside them.
- A trace shows the Narrator telling a mending, or a price, that the record does not hold.

## Sources

- `docs/design/smith-design.md`; `docs/design/long-tail-design.md` §3.1, §7; `docs/scope/long-tail-scope.md` §9.
- Decisions 0185 (a worn thing is an item of its own), 0058 (2 GP a day), 0061 (time in a place), 0075 (a site's world memory).
- `contract/protocol.md` §4.9, §4.12, §4.15, §4.18; `crates/nat20-world/src/map.rs` (`Place`); `crates/nat20-api-contract/src/world.rs` (`PlaceDm`, `PlaceKnown`); `crates/nat20-api-server/src/adapter/game/night.rs` (`pay_world`).
- nat20-studio main 93b4807: `worlds/wend/map.json`, `worlds/wend/npcs.json`, `scenarios/*/campaign.json` and `adventure.json`, `characters/*/build.json`.
