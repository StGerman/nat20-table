# 0130. A drawn scene marked certain loads at an arrival without a draw

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Stas put "arrival without a draw" into the Godmother's scope on 2026-11-23 21:10Z (`docs/scope/the-godmother-scope.md` §10 answer 1) and left the rule to the system design. Lev Neiman proposes option A in `docs/design/the-godmother-system-design.md` §5.2. Stas answered "ok" on 2026-12-12 17:53Z in the pack's thread (table #721), to the rule and to `certain` before `soon`; the record stays Proposed until the merge, which is his yes.
- **Replaces:** [0095](0095-arrival-in-file-order.md), Proposed and never accepted, written for deck piles.

## Context

A scene that reads a deed pays the deed back only if it comes to the table. The Godmother's dawn decision about Nell Hale must be the first thing Wendford puts to the party on the next contract (scope §2 items 7 and 10). Facts checked on main 5cecc6a:

- Deck files go (decision 0124). A card becomes a drawn scene, one text file with a typed `draw` and `decision`; the Narrator's draw by zone and moment and its pick stay (cards-become-scenes design §8 rules 2 to 4). None of that is built yet: API-64, ENG-52, MAP-41 and MAP-42 are todo.
- 0095 ordered an arrival pile by its file. There is no file to order now, and its review found that file order lets a recurring entry (`once: "contract"`) stand in front of a pile at every arrival.
- The `soon` queue exists (`crates/nat20-world/src/deck.rs`): an entry added with `soon` comes next in its zone with no roll. It is filled only by a choice's `add_card`.
- The pack is a site pack with no campaign: its session holds a world memory but is handed no drawn-scene entries.
- One of the four readers Wendford needs reads `killed_nell_hale`, which the death rule writes. No choice writes it, so nothing can `add_card` for it.
- A party arrives at a place once a contract, so a reader that loses a roll or a pick waits a whole contract.

## Options

### A. A mark on the reader: `certain` (proposed)
A drawn scene's `draw` may carry `certain: true`. At an arrival in its zone an eligible `certain` entry loads with no roll and no pick, before the `soon` queue and before the draw; a `soon` entry due at that arrival stays in its queue and is next at the following draw in its zone. (Changed on 2026-12-12 from "after the `soon` queue", on a review finding: main's draw takes an eligible `soon` entry first and returns it alone, a visit loads one scene, and a party arrives at a place once a contract, so one queued entry would have made the certain reader wait a contract. The cost moves to the `soon` entry, which can wait one arrival more; design §5.2.) Such an entry must have `when: arrival`, a non-empty `if` and `once: true`; of two eligible at one arrival the one whose deed is older loads, and the other is first at the next arrival there.
- Pro: it works whoever wrote the deed: a decision, a fight's end, a death, in a campaign or a site session.
- Pro: `once: true` and the required `if` make starvation impossible: a certain entry comes once, and only to a party that did the deed.
- Pro: the Narrator's draw is untouched for every other entry.
- Con: one new optional field on the entry type and one branch in the arrival draw.
- Con: an author can mark too much certain; a place with three certain readers earned at once shows them over three contracts.

### B. The writer queues its reader with `soon`
The dawn choice carries `add_card` with `soon` for its Wendford scene.
- Pro: no new field; the queue is on main.
- Con: a site session has no entries to add to, so the engine work is larger than A's.
- Con: it cannot serve a reader whose deed no choice writes (`killed_nell_hale`), and the writer must know its reader's id in another pack.

### C. Keep the draw as it is
- Pro: nothing to build.
- Con: the reader can lose the roll or the pick and wait a contract; Stas put this need into the scope for that reason.

### D. Order every arrival by a rule (0095's option A)
- Con: withdrawn. No file order exists, and any total order brings the starvation its review found.

## Decision

Proposed: A. It is the only option that makes every one of the four Wendford readers certain, and it changes the draw for nothing else.

## Consequences

- Contract: `certain` on the drawn-scene entry's `draw`, additive, DM only, on API-64's entry type (design §8). It lands after MAP-41 and ENG-52.
- Load refusals: a `certain` entry with `when` other than `arrival`, with no `if`, or without `once: true`.
- Content: six Wendford scenes. One for each of the three dawn deeds about Nell and one for `killed_nell_hale`; where a dawn deed and her death are both held, the older deed's scene loads first. One for each of the pack's two loss deeds, `fell_on_bald_hill` and `fell_under_the_oak`: a lost fight closes the pack in that world (Stas, 2026-12-12), and this scene is how the next company there hears why (design §6 rule 11).
- Decisions 0063 and 0089 are not narrowed: the Narrator's draw and pick stand for every entry that is not certain.

## Revisit when

- A trace shows a certain reader loading in place of a scene the Narrator would have picked for a fight (0089), and a player missing it.
- A second pack marks more than two entries certain at one place.

## Sources

- `docs/design/the-godmother-system-design.md` §3 question 12, §5.2, §8; `docs/design/cards-become-scenes-design.md` §6, §8.
- `crates/nat20-world/src/deck.rs`; `worlds/wend/deck/wendford.json`.
- The review of 2026-11-24 against 0095, in `git log -- docs/design/the-godmother-system-design.md`.
