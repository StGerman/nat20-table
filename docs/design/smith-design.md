# The smith («Кузнец»): design

Status: Accepted by Stas, 2027-01-02, 10:19Z (a card in the thread: «Чинит и продаёт»: the smith mends, and sells plain weapons and armor). Lev, 2027-01-02, on table main 0bb5b86b and studio main 93b4807. Stas on `long-tail-scope.md` §9 (2027-01-02, 09:49Z): gear breaks for good, and «Делаем кузнеца в v1». Decision 0186; it stands on `long-tail-design.md` §3.1 and decision 0185. Zoya's board check and Vera's read are quoted in §6.

## 1. Summary

One place on the road has a forge. A hero with a worn sword pays there, the company loses an hour, and the sword is whole. Gear worn after that place stays worn to the road's end.

The question: the smith is behind you, so is this fight worth your sword? The retelling: "We were a day past the forge when the slime came. I put the sword away and fought it with a torch."

## 2. What Stas would type

| He types | What happens |
| --- | --- |
| «Отнесу меч кузнецу» | 2 GP leave his purse, an hour passes, the sword is whole |
| «Сколько он берёт?» | The Narrator reads the place's price |
| «И кольчугу», with 1 GP left | Refused. Kit may hand him the coin first (`give`) |
| «Торгуюсь» | The smith says why not, in his own words (§10), and the map's price stays |
| «Куплю новый меч» | The smith sells him one at its SRD price (§14) |

All five.

## 3. What the world keeps

| Fact | Written by | Read by | The player sees |
| --- | --- | --- | --- |
| A forge's price | A writer: `smith_cp` on a place in `map.json`, beside `inn_cp` | `mend`; the place's views | "smith" in the place's words; the sheet's cure line |
| Who keeps it | A writer: `smith` on that place, a person's id | `mend`, against the deed `killed_<id>` | The forge leaves the place's words |
| The coin paid | The engine: a `ledger` entry | The trial balance; the seat | The "Paid" line of §6 |

No new record: wear is the item's id (0185, 1C), and the engine writes that deed already. The smith writes no deed and pays none of the nine owed rows of `worlds/wend/deeds.md`.

## 4. Rules

| | |
| --- | --- |
| F1 | Only a writer sets the price, for one thing, whatever its steps. No command or tool takes a price. |
| F2 | `mend{actor, item}` is the DM's, out of a fight, while the caravan stands in a place with `smith_cp`. `item` is a worn thing the actor wears or carries, by the id on the sheet. |
| F3 | All is checked first. Then, in order: the actor pays `smith_cp` to `world` (`ledger`, reason `repair`); core takes every step off, by W4's function without the spell (Rule 5); `item_mended`; an hour passes as `pass_time{hour}` does, so the day's travel shrinks. |
| F4 | Refused with nothing changed: no campaign, no forge here (`no_smith`), a whole thing (`not_worn`), a short purse (`insufficient_funds`: no credit, no shared pot; another hero hands the coin over first), and whatever refuses `pass_time`. A destroyed thing has no id to name. |
| F5 | When the place names its `smith` and the world remembers `killed_<id>`, the place's views carry no `smith_cp` and `mend` answers `no_smith`. The Narrator's place line then says why: "the forge is cold: the company killed its keeper". |
| F6 | Nobody's spells are asked: a company that knows Mending may still pay. |
| F7 | The sheet's cure line (W5) names one cure: Mending, when someone in the company knows it; else the forge here; else the first place with `smith_cp` in the viewer's `world.places`, which holds discovered places only; else nothing. |

Nothing waits on the model: if the Narrator never calls the tool, no coin moves, the thing stays worn and the cure line stays on the sheet.

## 5. Contract

Goals: the price is never an argument; a player learns of a forge only through a place they know. All additive (Rule 2).

| Piece | Shape | DM | Players |
| --- | --- | --- | --- |
| `PlaceDm.smith_cp`, `PlaceKnown.smith_cp` | copper; absent with no forge or a dead keeper | every place | discovered places, as `inn_cp` |
| `PlaceDm.forge_cold` | `true` when the party killed the keeper (F5) | yes | no field: they are told in the fiction |
| `mend{actor, item}` | result `{minutes, state}` | sends it | `not_visible` |
| `ledger` reason `repair` | as `inn`: public, to `world` | yes | yes |
| Reasons `no_smith`, `not_worn` | `rejected` | yes | never sent |

`item_mended` and `time_passed` are unchanged. `Place` in `nat20-world` gains `smith_cp` and `smith`; it refuses unknown fields, so the table lands before the studio. A `smith` who is no person of `npcs.json` is `bad_scene`.

## 6. What the player reads

«Ты» in Russian; a place stands after a colon, as in the table's other lines.

| When | English | Russian |
| --- | --- | --- |
| Cure line, forge here | The smith here will put it right for 2 gold pieces. It will take an hour of the day. | Здешний кузнец всё исправит за 2 золотых. Уйдёт час дня. |
| Cure line, forge elsewhere | There is a forge in Wendford. The smith will put it right for 2 gold pieces and an hour of the day. | Кузница есть в городке Вендфорд. Там всё исправят за 2 золотых и час дня. |
| Paid | You pay the smith 2 gold pieces. An hour goes by at the forge, and your longsword is as good as before. | Ты платишь кузнецу 2 золотых. Проходит час у горна, и твой длинный меч снова как прежде. |
| Purse short | The smith asks 2 gold pieces, and your purse holds less. A friend could lend you the rest. | Кузнец просит 2 золотых, а в твоём кошеле меньше. Недостающее может дать кто-то из своих. |
| A worn thing's button, at a forge | Take it to the smith | Отнести кузнецу |

The word before a place's name («в городке», «на постоялом дворе») is the map's own. The button sends the player's words, as every bag button does; with no forge here it is not shown.

**Vera**, one read, before the last change: "I knew what it cost and what it gave, and I could leave it alone. I would not close the laptop." A passenger: "Nowhere." She stumbled on "2 GP" ("GP is what?"), on a name after a colon ("For a second I had a smith called Wendford"), on "It takes an hour" ("an hour of mine, or an hour in the story?"), and did not believe the paid line: "The hour I was promised is not there; I pictured no fire, no hammer, no waiting, only a shop counter." Nor "worn", for a sword a slime has eaten, nor "whole again". The lines above are changed for each. The last two words are the long tail's: "eaten" and "as good as before" go there too. She reads the real lines at K4.

**Zoya**, board check: "The smith breaks no row and pays none of the nine owed." Her two findings are in: a haggler gets a reason from inside the world (§2), and a cold forge has its cause in the Narrator's view (F5). She also asked that a dead smith be remembered by a neighbour (§10).

## 7. The Narrator and an AI player

- **The Narrator** gets one tool, `mend_at_smith(actor, item)`. His place line reads "smith 2 GP a thing", and on arrival at a forge with worn gear in the company his wake says so. He plays the smith from the person's `look`.
- **An AI player** reads the same place line and its sheet's cure line, and asks in words. It has no tool for this.

## 8. Price and time

The companions start with 5 to 54 GP (Ilsa 5, Bren 54), a made hero with 13 to 36. A contract pays a Blade about 8 GP; an inn takes 4 or 8 SP a night. Recommended: 200 copper, the skilled hireling's day (decision 0058) and a Blade's own. Nobody is priced out of one thing; sword and mail cost half a contract's pay. The hour is the whole company's, and both contracts have a day limit of 4.

## 9. Out

- **Packs with no campaign.** Two packs run one (*Fair in Wend*, *The Way Back*). Five are sites, the Mill among them: no clock that moves, no place views, four of them no settlement. No smith there; wear goes on in the roster to the next contract's forge. Revisit when a site pack places a corroding monster.
- **A generic "service at a place".** Building ahead: the inn and the smith share a payment to `world`, one function already, and what each does is its own. The shop is the merchant milestone's.
- **Haggling, a smith's purse that grows, Smith's Tools.**

## 10. Who and where

Zoya's pick is **Wendford**: the first stop after the Highsteads on *Fair in Wend*, where MAP-78 puts the Gray Ooze; the night of the iron thieves on *The Way Back*, so the Rust Monster comes at the forge's door or just past it; the last stop of neither. Wendford's prose shows no forge today, so the studio PR adds it.

Her sketch of the person, not final text: **Gunnar («Гуннар», a working name)** mends the village's ploughs on a tally until harvest, but strangers pay gold at once, because strangers don't come back. That is his answer to a haggler, and it goes out of date when the company returns. He wants iron before spring: its price has gone up, and Fenn's bars roll past his door to the hills. He works in a flowered plastic shower cap with small holes melted in it by the sparks. If the company kills him, one neighbour in Wendford remembers it. One smith in v1.

## 11. PRs

| | PR | Size |
| --- | --- | --- |
| 1 | Table: contract, world and engine (§5), protocol §4, a fixture; after the long tail's T3 | M |
| 2 | Table: the tool, the wake line, the lines of §6 and §7, the button | M |
| 3 | Studio: the smith, the forge in Wendford's prose, his portrait; then the lock | S |
| 4 | Table: `buy` (§14): contract, engine, tool and lines | M |

The long tail's C1 leaves mending callable without the spell. No app PR.

## 12. Exit rows

| | Row | Lowest layer |
| --- | --- | --- |
| K1 | `mend` pays `repair` to `world`, swaps the id back and passes 60 minutes; another hero's worn sword stays worn | conformance fixture |
| K2 | Each refusal of F4 and F5 changes no purse, item or clock; a `smith` who is nobody fails `pack load` | conformance fixture; `pack load` |
| K3 | The cure line in each case of F7, in both languages | table test |
| K4 | Vera reads §6 | a person |
| K5 | An AI hero with a worn sword at a forge: does it ask, is the tool called, is the price told the map's (Dina) | a live run smaller than an exit run |

## 13. Risks

- **Nobody goes:** an AI hero walks past with a worn sword. K5 counts it; the wake line is the first answer.
- **The visit is nearly free** to a rich hero: its weight is the hour, and that there is one forge. The price is data.

## 14. The one question, answered

Stas, 2027-01-02, 10:19Z: yes, he sells too.

1. **A destroyed thing has no priced way back.** The only new sword today is one the Narrator lays down (`place_item`): free, at his word. The roster keeps the loss, and buying is the merchant milestone's (`things-scope.md` §4). Refinement: the smith also sells plain weapons, armour and shields at the registry's SRD value (`buy{actor, item}`, to `world`, reason `trade`); no stock, no selling. Cost: PR 4, and one line out of that milestone. Chain Mail is 75 GP, so lost mail comes back as something lesser. The recommendation was yes.

The choice of carrier is decision 0186; the price and the hour are data and one constant, easy to turn round.
