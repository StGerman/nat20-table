# Nine quests: the name that gets used, and the winter: system design

Status: Proposed. Lev Neiman, 2026-12-26, second pass, after Zoya's and Vera's reads (§16); seat lines and §16 by the thread. Main 5a662816; nat20-studio 09b1b8a; contract 1.0.0-dev.96. The winter: decision 0164 (Proposed, same PR). Author's read: no verdict on itself.

## 1. Summary

People in Wend come to the player because of what they put their name to, and can say who told them. The valley has a winter, and the player chooses where to sit it out. In spring a place played in autumn shows what their choice did, with no replay.

The moment a player would retell: "I vouched for one woman on a ship. Next morning a stranger found me on the quay: the boy who draws faces had told him whose name was on the paper." The question: what will they ask in your name?

Said early, to Stas: the engine cannot order nine quests, so the arc is carried per deed, and a party that plays three gets the turn once or not at all. Nothing plays the chain end to end (question 4).

## 2. Goals

Stas's seven decisions of 2026-12-25 and 26. The places, exit row 6 and the scope's record of them are table #987 (decision 0163).

## 3. Litmus: five phrases at the table

| Stas types | Answered | By |
|---|---|---|
| «Откуда ты про меня знаешь?» | yes | `told` (N4) |
| «Скажи им, что меня тут нет» | partly | the no is a deed (N6); the lie is the engine's roll |
| «Перезимуем в Вендфорде» | yes | W2 to W4 |
| «Как там Лора?», in spring | yes | her place's reads (S1) |
| «Передай парню, что вернусь весной» | no | no dated promise exists (§11) |

## 4. Records

| Fact | Who writes | When | Who reads | Where the player sees it |
|---|---|---|---|---|
| Who told them (`told`) | the engine | a read with `heard_from` loads | the Narrator's brief; Dina | the person names their source |
| The season | the engine | the turn only | every scene load and pack start | the clock line; what is offered |
| `wintered:<place>` | the engine | a winter turn | that place's spring reads | that household's spring |

`gives` (§5) is pack data. Cut: any count of name deeds; a record of a household's winter; the player's own telling of theirs (0071).

## 5. A. The arc with no counter

**Exists:** a deed's `saw` (0077); from the Godmother's accepted design, a scene header's `reads` (`if`, `unless`, people placed) and `certain` scenes that load at an arrival (0130).

**Missing:** who told them; a check that somebody could have; any load outside a contract, since draws run only inside one and a site session holds no deck (Zoya's blocker, confirmed in `campaign.rs`).

**Rules**, each a test with no model unless marked.

- N1. A choice that gives the party's name, mark or word marks its `remember` with `gives`. Promised work gives; a payment does not. (A person: Zoya's board.)
- N2. A scene that writes a `gives` deed stands at least one roster person.
- N3. Every person a reader of a `gives` deed places or names was present at its writing, or the read names in `heard_from` who told them, and that teller passes this rule, with no loop. A teller is a person; a copy of a drawing is not. `nat20-dev pack deeds` fails otherwise. Unmarked deeds keep today's rule, so no pack on main turns red.
- N4. At run time such a read holds only if the teller is in the deed's `saw` and was alive after the deed's day. When its scene loads the engine writes `told {who, from}`.
- N5. No quest needs another: it reads another pack's deed only through a read. Every `gives` deed has a reader outside the quest packs: an ask at a hub or a `remembers` line.
- N6. An ask is a `certain` scene at a hub, gated by a `gives` deed: a read places the person who heard, and its decision (0131) has a refusal, each outcome writing its own deed. A `certain` scene loads wherever the party arrives at its place: a contract's arrival, as today, and the opening of a site session there, before the pack's first scene. No deck, no roll.
- N7. Nothing counts deeds: no field, prompt line or view.

`heard_from` lives on a read and nowhere else; a `draw` gains nothing.

**The turn, per deed.** The name helps where it is given: the choice's own effect. It takes away quiet passage where its ask stands: later, on arrival at a hub, by someone told. Three quests in any order work, in a contract or between: a `gives` deed and its hub ask are a whole.

**Each quest's part** (the review's material, as Zoya corrected it):

| Quest | Part |
|---|---|
| Малая вода | the word helps, where work was promised; a nail paid is unmarked. The boatman copies it |
| Жёлтый флаг | the name is given and works (`signed_the_keeper_off`). Lora tells the boy who signed, never why; the first ask starts here |
| Полный пансион | the man already sitting under another's name; reads the son's deed |
| Плясуны | the hanged man asks his favour and reproaches no one: nobody told him. With surety stood, the father lives and the unnamed debtor hangs |
| Пещеры дракона, От заката | none: the first on purpose, the second until Stas's yes |
| Дамба | the mark as witness; the surveyor saw it and tells; the copy is shown at Saltmouth |
| Ягнятопад | the mirror (§8) |
| Костры | a sign to everyone; unmarked, a fire is not a name |

The son on the lighter is the second reader of his two deeds, for when «Плясуны» is never played.

**Where the author writes it.** `gives` on the choice; the ask as a `certain` scene under `worlds/wend/`, `heard_from` on its read. `pack deeds` generates `worlds/wend/names.md`: each `gives` deed, its witnesses, tellers, askers.

**Owed, with PR 9:** roster records for the boatman, the harbourmaster's boy and the surveyor; readers for the boatman's bargain, the Dyke mark and each refusal. No carrier yet: sending deeds for three quests, the boatman's shout.

## 6. B. Winter

Decision 0164. Wend's seasons: `late_autumn`, `spring`, `late_spring`.

- W1. The world's memory holds `season`. A campaign block, a gate and a read may name their seasons; none means any.
- W2. Only `turn_season` moves it, one step forward, at a place the map marks `winter` (Wendford, the Highsteads, Saltmouth), never while a contract is under way or a decision waits.
- W3. Before the offer, every `certain` scene due at that place loads. The table sends the turn only on the human's own yes, never on a timeout. The offer lists every thread that ends with the season and that the human's character knows of; its authored `lapses` line says what becomes of it.
- W4. The turn does only what the table below says. Its one deed is `wintered:<place>`, on a winter turn.
- W5. A pack out of season does not start; the line says what is open instead.
- W6. A `heard` or `remembers` line with a season word names its seasons, or `any` when it stays true (Odda's twenty autumns); `pack load` fails otherwise.
- W7. The Narrator is given the season and its note from the world file at every scene opening.
- W8. After a turn the reads tell the household's winter. The Narrator asks the human for the hero's own and tells none of it (guardrail 8); Dina flags one that does.

| Thing | At the turn |
|---|---|
| Clock | 08:00 on the next season's first day, never back; the seat shows the season |
| Contracts, wages | none open (W2). Both contracts name `late_autumn`: Fenn's offer lapses, the list says so, and spring has no contract (question 3) |
| Debts | deeds; none settled or changed. Salt for wool falls due at shearing; in spring the neighbours ride down to ask for time, if a debt stands and Fenn lives |
| Purses, things, XP, wounds | unchanged, no coin moves (question 2); Exhaustion and malnutrition clear |
| Dated promises | the engine holds none; a thread that cannot wait carries `lapses` |
| The dead, cards, places | the dead stay dead and nobody dies; `soon` entries out of season are dropped; no place closes |

**Households.** Nothing computes a winter: a household's spring is its place scene's reads, written by hand. `pack deeds` prints how many are owed.

**Reworded by hand in PR 8, outside W6:** the map note "Since winter" (hidden, it would un-strike the border); five character sheets; lore; «Камень A»'s "since the spring".

## 7. C. The spring coast

- S1. Spring text is a read (the Godmother's design §4) with one more optional field, `season`. With `unless`, no read stands a dead child beside his mother.
- S2. Every ending deed of a quest has a read in that quest's place scene; `pack load` fails otherwise.
- S3. A quest whose ending deed is held does not start again: its place scene loads with what holds, and no fight. An unfinished quest may hang a fight on a read, as «Плясуны» does.
- S4. The Saltmouth quests play in any season. The Mill, the Godmother and «Костры» name `late_autumn`; «Ягнятопад» names `late_spring`.

**Owed, with PR 10:** `wintered` reads at the three wintering places; spring readers for the Godmother's `left_pay_with_gwyn`, `asked_who_stands_godmother`, `children_given_back` and `carried_them_out`, and her lapse line; the five salt deeds' second reader (her scene 7 is the first).

## 8. Yetta, and anyone who repeats

The Narrator's tool `say_back {speaker, entry}` names a transcript entry; the table pastes it whole. Only speech the human typed in this scene; with none, she repeats a companion. Dina flags the hero's voice in another mouth with no such call. Bible guardrail 8 allows it (nat20-studio #25, merged 2026-12-26).

## 9. D. Contract

Goals: who told whom comes from the record; every seat sees the season; no turn without the human's yes; a `certain` scene loads with no contract; no deed id reaches a player view.

| Addition | DM | Owner | Others |
|---|---|---|---|
| `DeedDm.told: [{who, from}]` | yes | no | no |
| `ClockView.season`, `season_day`; a place's `winter` mark | yes | yes | yes |
| Command `turn_season {at}`, with its refusals; start refusals `season_ahead`, `season_over` | yes | yes | yes |
| Event `season_turned {from, to, at, clock}`; DM also `wrote`, `dropped` | all | the four | the four |
| Query `season_offer`: `to`, `at`, the `lapses` lines | all, with thread ids | lines their character knows | the same, per viewer |
| `new_session.site` carries its place's `certain` entries | yes | no | no |
| On a read, a gate and an entry (API-64, API-73): `season`, `heard_from`, `lapses`; `remember.gives` | yes | no | no |

All additive (Rule 2); the roster stays format 2; `say_back` crosses no engine wire.

**Seat lines, third draft** (3, 4 and 7: a button and the sentence under it; each turn's words live in the world file). The second draft is what Vera read last (§16); the third answers her and she reads it again at PR 5:

1. "{Place}. If you stay here for the winter, this will happen without you:" / «{Место}. Если останешься здесь на зиму, вот что случится без тебя:» The `lapses` lines under it are in the future tense, one to a line.
2. Empty list: "Nothing you know of is left undone." / «Незаконченных дел, о которых ты знаешь, нет.»
3. "Stay the winter": "Stay the winter, and it is spring. You will be asked how yours went." / «Зимуем»: «Зимуем — и уже весна. Как прошла твоя зима, тебя спросят.»
4. "Not yet": "Nothing hurries you. Winter comes only when you ask for it." / «Ещё нет»: «Спешить некуда. Зима придёт, только когда попросишь.»
5. "This opens in spring. Spring comes after a winter you stay for. You can do that in {places}." / «Это откроется весной, а весна придёт, когда перезимуешь. Остаться на зиму можно в этих местах: {места}.»
6. "That was an autumn matter, and autumn is behind you. Open now:", then one name to a line / «Это было осеннее дело, а осень позади. Сейчас открыто:»
7. Second turn, with its own list as in 1 and its own "Not yet". "Stay till the flocks go up": "Stay, and it is late spring." / «Ждём»: «Ждём — и уже конец весны.»

## 10. Failure

- A check fails: the PR is red and names the person, deed or line.
- The teller is not in `saw`, or died first: the ask does not load; the hub's `remembers` line still shows.
- The Narrator names another source, or tells the hero's winter: Dina's flag. `say_back` names anything else: refused.
- The human does not answer the offer: no turn. The offer and the turn need no model.

## 11. Out

- Still not held from the review: Fenn never leaves (a contract offer has no date); no detour inside a contract; the boatman's shout has no deed.
- A dated promise, a letter, a carried message: a later box.
- Word spread by a place ("the quay knows"): a teller is a person.
- A winter table, a death over winter, lifestyle costs (0164, B and C); a second year.
- Other new people; scene text; rows and prices.

## 12. PRs

| # | PR | Lands | Waits on |
|---|---|---|---|
| 1 | studio: nine places | the places, `the_dyke`, `flats_way`, the lighter's zone | Zoya's list accepted |
| 2 | table: who told whom | `told`, `heard_from`, `gives`, N2 to N5, `names.md` | API-73 |
| 3 | table: a `certain` scene with no contract | N6; 0130 gains the clause | API-77, API-73 |
| 4 | table: the season | §9's season rows, W1, W2, W4, W5 | 0164 |
| 5 | table: the offer | W3, W7, W8, the seat lines | 3, 4; Vera's second read |
| 6 | table: stale lines | W6 | 4 |
| 7 | table: `say_back` | §8, Dina's two checks | nothing |
| 8 | studio: seasons | `seasons`, their notes and turn words; `late_autumn` on five packs (§6, S4); §6's rewording | 4, 6 |
| 9 | studio: father and son | the two, the ask on the quay, the son on the lighter, `gives` marks, what §5 owes | 2, 3; MAP-71, MAP-83; Zoya, Vera, Stas |
| 10 | studio: spring | what §7 owes; the way down (question 3); a quest's reads ride on its own row | 3, 8 |
| 11 | studio: «Ягнятопад» in `late_spring` | MAP-81 | 4, 7 |

## 13. Risks

**Most likely to sink it: the ask stands at a hub where the party never opens a session.** Cheapest test, no model: a site session opened at the hub with the deed held loads the ask first.

## 14. Exit rows

| # | Row | Lowest layer |
|---|---|---|
| 1 | N2, N3, N5, S2, W6 on a fixture tree | a test with no model, in CI |
| 2 | N4 (teller present, absent, dead); N6 in a contract and a site session; W2, W4, W5; S1, S3 | a test with no model |
| 3 | W3: due scenes first; exactly the known threads; no turn without the human's yes. `say_back` pastes the entry, refuses any other | a table test, scripted seats, no model |
| 4 | Every `gives` is marked and gave something there (Zoya); the offer lines and one spring opening, with W8 (Vera, Dina) | a person |
| 5 | The chain, if question 4 is yes | a live run smaller than an exit run |

## 15. Questions for Stas

Rulebook silent, rule followed: only the human's yes turns a season.

1. **What turns the season.** (A) Only the player's yes; the list of what will not wait is the pressure. (B) Also a first frost, on a day every seat sees coming. **Pick: A now.** B costs an honest day count in every quest.
2. **What a winter costs.** (A) No coin: the cost is what lapses and where you were not. (B) SRD lifestyle per day from the purses. **Pick: A.**
3. **The way down in spring.** (A) One `certain` scene at the Highsteads, only when a debt stands and Fenn lives; the trip in one line. (B) A third contract. **Pick: A.**
4. **The chain, played once.** Exit row 6 already plays «Жёлтый флаг» once, all AI. (A) That run goes on: the ask on the quay, the winter, the quay in spring. (B) It ends with the quest, and the ask and the winter have tests only, so nobody will have seen an ask arrive. **Pick: A.**

## 16. Zoya and Vera

**Zoya's board check, on the first pass** (2026-12-26):

> Not yet: the arc holds, its carriers do not. Asks are drawn scenes, and draws run only inside a contract; between contracts and in spring there is none, so the son's ask, the way down and the Godmother's Wendford scenes never load. Owed: hub scenes that stand them without a draw; roster records for the harbourmaster's boy and the boatman; a living teller for the Dyke's copy; the son on the lighter as second reader; `if` and `unless` on spring blocks, or a dead Joss stands beside his mother; Highsteads blocks for the Godmother's three breakfast deeds; a reader for `carried_them_out` after winter. `wintered` is paid only at Wendford, the Highsteads and Saltmouth: offer no other place. S4 is unsafe for the Mill, the Godmother and «Костры»; all three name `late_autumn`. The five salt deeds are paid in the Godmother; spring is their second reader. Vera's read is owed.

This second pass takes every point: N6 (asks load without a draw), the owed lists in §5 and §7, W2, S1, S4. She has not read the second pass; each content PR has her read.

**Vera, on the seat lines.** First draft: "say yes how? There is no "yes" on the screen", "Lose how? Does Fenn find someone else, does the boy go away, does something bad happen to him?", and at a closed season "The door is shut and nothing is offered in its place". Second draft:

> I can agree, and it is spring at once, or say not yet and go on with autumn. There is no hurry: winter comes only if I ask.

> press "Not yet" because of the boy. I would go to Saltmouth and find out what he wants.

> Nowhere [a passenger] on the winter choice; there I was choosing. The nearest was "[Wait here]": one button, nothing named that I give up, no "not yet" beside it.

> But if I am in Wendford, how do I know the day he stops? It is the screen that knows it, not me.

She smiled at "Winter here, and it is spring" and at «Зимуем — и уже весна». Would Vera get through the winter offer alone? Yes on the second draft, with the places list read twice; the third draft answers what she asked.
