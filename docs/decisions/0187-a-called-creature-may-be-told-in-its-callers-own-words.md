# 0187. A called creature may be told in its caller's own words, for one turn

- **Status:** Proposed
- **Date:** 2027-01-02
- **Decided by:** not yet. Stas supported the shape in the project chat, 2027-01-02 («Да, это как раз ограничение "Приказа"»; «100% поддерживаю»). The details are Lev Neiman's proposal in `docs/design/summons-order-in-words-design.md` and wait for his read.
- **Adds to:** [0183](0183-a-called-creature-follows-its-callers-standing-order.md), which stands. It does not supersede it.

## Context

Decision 0183 gives a called creature five orders, carried out by the engine with no model call. It names the cost itself: "fly there, knock the lamp over, come back" is not an order. Under "How the order is given" it rejected free words the Narrator reads on the creature's turn as "option C's cost with A's name".

What changed since:

- Stas named the lamp as the limit of the five, the day he accepted them, and supported a sixth order in the player's own words.
- The cost is not option C's. C was a Narrator wake for every called creature on every turn. Here a wake is spent only on a turn the player asked for in words; the five stay free, and a fight with no such order costs what it cost before.
- C's second fault does not apply. There the player was told what their creature did. Here the words are the player's, kept as given and shown back on their sheet.
- Decision 0182, accepted the same day, lets the Narrator decide while the engine keeps the facts.

Facts checked on main 2e0a9b34 and fork `master` ca626936:

- An option can take words: `takes_words` and `submit.words`, 1 to 25 words, none naming a DC or an AC (Suggestion, protocol §4.22).
- The Narrator already plays a body that is not its owner's, by the `drive` wake and tool (decision 0157). That path is reached only for a creature with a seat. A scripted creature never stops the engine: the policy runs it inside the command.
- Core can spend a creature's action on an ability check (ENG-111, done). The table's half is API-130, to do.
- The Narrator's `request_check` carries no outcome sentences. The stake (`docs/design/stake-before-the-roll.md`) is Proposed and parked.
- No tool of the Narrator lays a condition, moves an unwilling creature or changes a roll. A scene has one ambient light, set by its file.

## Options

### A. Five orders only (0183 as accepted)
- Pro: nothing to build; no model call on any called creature's turn.
- Con: a typed order that is none of the five gets the player's options back. Stas named this as the limit.

### B. A sixth order in the caller's words; the Narrator plays that one turn through `drive` (proposed)
- Pro: any errand a body can do in a turn. The words are an option, so the tap, the typed line and an AI player's tool work as for the five.
- Pro: one new piece, a scripted creature's turn that waits for the DM. The words, the wake, the tool and the roll exist.
- Pro: a familiar still cannot attack: the engine lists no option that harms, and no tool on that turn changes another creature.
- Con: two Narrator wakes for each such turn, the `drive` wake and its telling, and up to 30 seconds of waiting.
- Con: what a success makes true of the place is told and not held by the engine. The lamp goes out in the story, and nobody's roll changes.
- Con: exceptions to O2, O6 and exit row 5 of the accepted design.

### C. The Narrator writes a plan when the order is given; the engine carries it out
In the mapping wake the Narrator writes where the creature goes, the check and both outcomes. On the creature's turn the engine walks, rolls and keeps one, with no model.
- Pro: no wake on the creature's turn for the human; O6 stands whole.
- Con: a new kind of record and a new executor in the engine. A plan cannot adapt to a board that changed before a familiar's own Initiative. An AI player has no mapping wake, so it needs a Narrator wake anyway.

### D. More fixed orders (fetch, use a thing at a place)
- Pro: no model call.
- Con: the engine cannot say what comes of "use" without somebody judging it, and every new verb is a new corridor.

## Decision

B is proposed: the shape Stas supported, built almost wholly from what exists. It beats C because it adds one piece instead of a plan format and its executor, and because the Narrator sees the board as it is on the creature's turn. It beats D because it answers words nobody foresaw.

## Consequences

- Core: a sixth order, for the creature's next turn only, and no harmful option for a creature that cannot attack (design rules O8 to O13).
- The wire: one option id, a scripted creature's turn the DM plays, `release` on it, one event, one enum value (design 19.10). The table's tools start passing `words`, which they drop today, so a hero's Suggestion gets its course as well.
- The table: the loop gives such a turn to the `drive` path; `drive` takes a check with two sentences, kept in the transcript (rules T8 to T13).
- The accepted 15 PRs neither change nor wait. This is 5 pieces, 6 PRs with the pin.
- The same played turn serves Command's own word, decision 0188.

## Revisit when

- Dina's count on a live run shows tellings that claim an effect no event holds, more than once a fight: then the first typed effect (the scene's light) and the stake.
- AI players give an order in words most rounds, or the human waits on a played turn more than they enjoy it.
- The mapping wake sends to words what one of the five would have done, more than one phrase in five.

## Sources

- `docs/design/summons-order-in-words-design.md`; `docs/design/summons-design.md` §4.1, §5, §12, §14.
- Decisions 0183, 0157, 0156, 0182, 0083.
- `crates/nat20-table/src/table_loop/driven.rs`, `crates/nat20-table/src/tools.rs`, `crates/nat20-api-server/src/adapter/game.rs`, `contract/protocol.md` §4.22; fork `core/src/systems/called/`.
