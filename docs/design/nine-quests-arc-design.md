# Nine quests, and the name that gets used

Status: Accepted, 2026-12-26, Stas's `/lgtm` on table #988. Lev Neiman's second pass, cut down by the thread the same day after Stas parked the winter for v2 (decision 0164) and asked whether we were overcomplicating.

## 1. What the player gets

People in Wend come to the player because of what they put their name to, and can say who told them.

The moment a player would retell: "I vouched for one woman on a ship. Next morning a stranger found me on the quay: the boy who draws faces had told him whose name was on the paper." The question across the nine quests: what will they ask in your name?

It is carried deed by deed, not by an order of quests or a counter. A party that plays three of the nine, in any order, gets it wherever it gave its name.

## 2. How a quest is written for it

These are writing rules. Zoya reads for them in the board check every quest's PR already has; nothing new checks them.

1. When the party gives its name, mark or word, that choice helps there and then, and its deed has a reader outside the quest: someone who comes to ask.
2. The one who comes says who told them, and that person was there. The scene's text names them, so the Narrator can answer «Откуда ты про меня знаешь?».
3. The teller has a roster record. If a deed can remove them, the scene has an `unless` for it.
4. The asker can be refused. The refusal is a deed too.
5. No quest needs another. Without the deed, nothing is missing.
6. Coming back to a finished quest's place shows what the party's choice did there. The quest does not start again.

The scenes use what the Godmother's design already gives them: `if` and `unless` on a scene and its lines (API-73), and a `certain` scene that loads at an arrival (API-77, decision 0130).

## 3. Each quest's part

The review's material, as Zoya corrected it.

| Quest | Part |
|---|---|
| Малая вода | promised work gives the party's word; a nail paid does not. The boatman remembers who promised |
| Жёлтый флаг | the name is given and works (`signed_the_keeper_off`). Lora tells the boy who draws the arrivals who signed, never why. The first ask starts here, on the quay |
| Полный пансион | a man already sits under another's name; the son's father is here |
| Плясуны | the hanged man asks his favour and reproaches no one: nobody told him. If the party stood surety, the father lives and an unnamed debtor hangs |
| Пещеры дракона | none, on purpose |
| От заката | none until Stas answers the night of the carters' key |
| Дамба | the party's mark as witness. The surveyor saw it made, and tells it in Saltmouth |
| Ягнятопад | the mirror: Yetta uses the party's voices instead of their names |
| Костры | none: a fire is a sign to everyone, not a name |

The father and the son link «Жёлтый флаг», «Полный пансион» and «Плясуны». The son on the lighter is the second reader of his deeds, for a party that never plays «Плясуны».

## 4. «Ягнятопад» in autumn

It plays in late autumn like everything else, before or after the Godmother. Gwyn brought the flock down at the first frost and counted short: some have gone back up to the high pasture. She says only that. (For the DM: Yetta whistles them up, in Gwyn's whistle.)

Yetta's accepted text changes in five places, and Vera reads it again with MAP-81's studio PR:

- "at shearing" and "every shearing" become the autumn count;
- her sunburn becomes windburn;
- she picks burrs at the wool shed and hides behind the wall later, as now, and never picks them at the gap;
- the scene says how Gwyn's dog died only when `told_gwyn_of_her_dog` is held, because until then she does not know;
- Joss, who may live with Gwyn by then, is left out of any renaming.

Yetta borrows voices, the hero's included, and may say anything in them. It is her speaking, so bible guardrail 8 has nothing to add. No tool pastes the player's lines and no check looks for them.

## 5. The one change in code

As designed, a `certain` scene loads only inside a contract, because a site session holds no deck (`SiteWorld`, `crates/nat20-api-server/src/campaign.rs`; found by Zoya). So the son's ask on the quay would never load between contracts.

When a site session opens at a place, that place's eligible `certain` scenes load first, by decision 0130's order. No roll and no pick. Decision 0130 gains this clause in the PR that builds it, which also settles the contract change, contract first.

## 6. PRs

| # | PR | Waits on |
|---|---|---|
| 1 | table: a `certain` scene at the opening of a site session | API-73, API-77 |
| 2 | studio: the father and the son, the ask on the quay, the son on the lighter; roster records for the boatman, the harbourmaster's boy and the surveyor | 1; MAP-71, MAP-72 |

Everything else rides in the quests' own rows (MAP-71, MAP-72, MAP-79 to MAP-86). Their rows are API-104 and MAP-89.

## 7. Exit rows

| # | Row | Lowest layer |
|---|---|---|
| 1 | A site session at the quay with the deed held opens on the ask; without the deed, or with the teller dead, it does not | a test with no model |
| 2 | Each quest's board check answers §2's six rules | a person (Zoya) |
| 3 | The ask is seen to arrive: the all-AI run of «Жёлтый флаг» (exit row 6) goes on to the quay when PR 2 is in; if MAP-71 closes first, a short run from its saved world | a live run smaller than an exit run |

## 8. Out

- Seasons, winter, and the coast in spring: v2 (decision 0164).
- From the second pass, cut as more machinery than nine quests need: a mark on deeds that give a name, a field for who told whom with its check, a generated list of names, the tool that pastes the player's line, and Dina's checks for each. If askers turn out to name people who were not there, the check comes back first.
- A dated promise («передай парню, что вернусь весной»), a letter, a carried message.
- Word spread by a place ("the quay knows"): a person tells.

## 9. Zoya

Her board check of this version, 2026-12-26:

> Not yet, by two small fixes. The arc holds without an order, a counter or a season, and §5 gives the son's ask its carrier. Owed: roster records for the boatman and the harbourmaster's boy, or rule 3 and exit row 1 cannot be checked; and a new reason for Gwyn's flock, because the Godmother opens after the first frost. Yetta's autumn text needs more than "shearing" changed, and Vera's read. `herded_gwyns_sheep` is still owed its reader in «Ягнятопад». Struck for v1: the winter's pay-offs, by decision 0164.

Both fixes are in: rule 3 and PR 2 carry the records, and §4 has her reason for the flock and her changes to the text. `herded_gwyns_sheep` is read in MAP-81.
