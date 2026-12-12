# The Way Back

The second contract of Milestone 11 (MAP-12, design "The Way Back"): the Undersigned, as Hired Blades, escort Fenn Lusk's wagon of salt and iron from the Saltmouth fair back up to the Highsteads. About four game days and up to two hours of play, on the shared Wend map (`worlds/wend/`). The human plays a Hired Blade; the merchant is an NPC. Played after *Fair in Wend* on the same roster, it is the exit pair's run 2: the road remembers the first contract. Played alone, on a new party, the cards that read deeds are not in the pile, and the rest plays as written.

Everything in this folder is for the DM. Players see only what the DM narrates, the engine's lines and, for AI players, their own card.

## Places and scenes

| Place (world) | Scene | Beat |
|---|---|---|
| Saltmouth (start) | `twb_wendmouth` | Social: Odda hands the company on, the advance |
| Every stretch and camp | `twb_road` | Exploration: road cards and fights |
| Wendford | `twb_wendford` | Social: the price of salt, the reeve |
| The Highsteads (destination) | `twb_highsteads` | Narrative: arrival, the pay, the end |

## What is where

- `campaign.json`: the skeleton and the campaign in one file, the adventure.json format plus the engine's `world` block (map, start, route, caravan, escort, each place's scene) and the run's `day_limit`, which counts from the contract's first day. Its schema is `game/schema/adventure.schema.json`.
- `scenes/`: the engine's scene files: anchors and checks. Every place scene has a `by_the_wagon` anchor, where the world's place NPCs stand.
- `prose/`: the premise and truth, one file per scene, and Fenn Lusk in `prose/npcs/`. Odda Vell's is a copy of *Fair in Wend*'s.
- `deck/`: Fenn's three cards (*Wet salt*, *Men at the iron*, *Salt on credit*), *The fair price*, and *The bridge again*, an arrival card of the Millbeck bridge (MAP-14). They join the world's deck only while this contract runs.
- `cards/`: the four pregens' personality cards, the same as *Fair in Wend*'s.
- The map, the world's cards (among them *Gwyn's news*, or *Gwyn's cheese* when the Blades spoke Col out of the stocks) and the people of each place are the world's: `worlds/wend/`.

## Play and check it

```bash
cargo build --release -p nat20-api-server
npm run pack:check -- scenarios/the_way_back
# DEPRECATED(CON-56): a saved party (--roster) plays on the TS table until rosters reach the Rust table.
node --experimental-strip-types --no-warnings game/src/play/full.ts --pack scenarios/fair_in_wend --roster <name>
node --experimental-strip-types --no-warnings game/src/play/full.ts --pack scenarios/the_way_back --roster <name>
```

Our own text, CC-BY-4.0, credit "nat20-table contributors".
