# 0183. A called creature follows its caller's standing order

- **Status:** Proposed
- **Date:** 2027-01-01
- **Decided by:** not decided. Drafted by Lev Neiman with the design `docs/design/summons-design.md`, at Stas's ask in the Summons thread; Stas decides

## Context

Summons puts creatures on the map that answer to somebody: a familiar, the beast from a Bag of Tricks, a gem's elemental, a steed. Each takes turns in a fight, and somebody has to decide them.

Facts checked on main 12744a10 and fork `master` 4eb1188a:

- A creature's control is `client` (an agent or the human answers its prompts) or `scripted` (the adapter's policy decides, `scripted_action`). Nothing says that one creature answers to another.
- The policy already reads an order before its own mind: a creature under Command does what the word asks (`follow_order`, from core's `systems::compelled::decide`).
- The human's typed words in a fight are mapped to one of their own options by a Narrator wake (`map_human_words`). An AI player picks from the same list of options in the wake of its own turn.
- Rule 3: a player agent's tools bind `viewer` to that agent's own handle, and an agent never chooses its viewer.
- The SRD words it three ways. The Staff of the Python: "you can mentally command the snake (no action required) … You decide what action the snake takes and where it moves during its turn, or you can issue it a general command". The Bag of Tricks: a Bonus Action commands the creature's next turn, and "in the absence of such orders, the creature acts in a fashion appropriate to its nature". The Silver Raven and the Pipes of the Sewers: "if you issue no commands, the creature defends itself but takes no other actions". A familiar "acts independently of you, but it obeys your commands".
- Every called creature but the familiar takes its turn "immediately after you", so an order given on the caller's turn is carried out before anyone else acts.
- Spiritual Weapon and Flaming Sphere have no turn. Their caster moves them with a Bonus Action, which core already offers for Heat Metal's second burn. They are outside this choice.

## Options

### A. A standing order, given as the caller's own option; the engine carries it out
On the caller's turn, and out of a fight, the caller's list of options holds the orders of each creature they called: attack, help, go, heel, dismiss. Taking one costs what the entry says, mostly nothing. On the creature's turn the engine does what the order says and ends the turn. With no order the creature follows its entry's default: its nature (the bag), or keeping to its caller's side and defending itself (the rest).
- Pro: one list and one turn for the player; the human's tap, the human's typed words and an AI player's tools work as they do today, because an order is an option.
- Pro: no prompt and no model call on the creature's turn; Rule 3's binding is untouched, since the caller submits as themselves.
- Pro: it is how the SRD words the python, the bag and the raven.
- Con: five orders, not a free turn. "Fly there, knock the lamp over, come back" is not an order; in a fight it falls back to the player's options.
- Con: a familiar acts on its own Initiative, so its order may meet a changed board; the order then ends and the default takes over.
- Con: an AI player who never thinks of its familiar is never asked about it.

### B. A prompt of its own each round, answered by its caller
The creature is `client`, and its prompts go to its caller's seat or agent.
- Pro: the whole turn every round, and the closest to a table of people.
- Con: one more wake for each creature each round for an AI player, and a second turn for the human that is, for a familiar, mostly Dodge.
- Con: a player's tools would submit as a second creature. Rule 3 would have to say "its own handle, or a creature it called", and the seat wire would carry a second actor.
- Con: the scope's exit row 5 (no model call added to a round) cannot hold.

### C. The Narrator plays it
The turn is driven as a compelled body's is (decision 0157): the Narrator picks from the body's options and tells it.
- Pro: the machinery exists (`turn_driven`); the telling is rich.
- Con: a Narrator wake for each creature each turn.
- Con: the player called the creature and is then told what it does. Decision 0157 accepted that for a body taken from the player by a foe, with a save every turn to take it back. Here nothing was taken.

### How the order is given, under A
- **An option of the caller** (chosen): `order/<handle>/<verb>` in the caller's `legal_actions`. No new command, and every way of choosing an option already works.
- A new command, `order{creature, verb, target}`: a second way to act on one's turn, which the seat, the mapping wake and the AI players' tools would each have to learn.
- Free words the Narrator reads on the creature's turn: option C's cost with A's name.

## Decision

Proposed: A, with the order as the caller's own option. It beats B because the player directs in the place and the turn where they already direct their hero, and it costs no wake and no change to Rule 3. It beats C because the creature stays the player's.

## Consequences

- Core keeps who called a creature, the order it has and the entry's default, and decides what an order means on a turn; the adapter's policy carries it out before its own choice, as it does for Command (design rules C1 to C6, O1 to O7).
- The contract gains option ids, an optional field on an option and a list in state; no command (design §7).
- The bag's order lasts one turn and costs a Bonus Action; every other order costs nothing and stands until changed, until its object is gone, or until its caller is Incapacitated.
- The `player` prompt has to say that a called creature does nothing new unless told: nothing asks an AI player about it.
- A foe's or an NPC's called creature is never ordered; it follows its default.

## Revisit when

- A run's report shows a human who typed an order in a fight and got their options back more than once in a fight.
- A live scene shows AI players who call and never give an order.
- A second human sits at the table, or a creature is called that the SRD gives a mind of its own.

## Sources

- `docs/design/summons-design.md` §4.1, §5, §7; `docs/scope/summons-scope.md`.
- Nina's references on this choice: design §17.
- SRD 5.2.1: Find Familiar, Bag of Tricks, Staff of the Python, Figurine of Wondrous Power, Pipes of the Sewers, Elemental Gem.
- Decisions 0157 (a compelled hero is driven by the Narrator), 0076 and the allies design's rule A4 (allies are scripted), 0171 (a mark).
