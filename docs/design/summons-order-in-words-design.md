# Summons: the order in words, and Command's own word (section 19 of the Summons design)

Status: Proposed 2027-01-02, added after acceptance. Lev Neiman, branch `table/summons-order-in-words` at main 2e0a9b34; fork `StGerman/nat20` `master` at ca626936, where ENG-121 is merged (core #314); table pin b13ccafb; contract 1.0.0-dev.135. This page adds to the accepted `docs/design/summons-design.md` and is numbered as its section 19, so it can be appended there unchanged. The accepted text and its rule ids stay as they are. Decisions: 0187 (the order in words) and 0188 (Command's own word), both Proposed. Zoya and Vera have read it; 19.16 quotes them and says what changed.

What Stas said, 2027-01-02, in the project chat:

- On «подлети, опрокинь лампу и вернись»: «Да, это как раз ограничение "Приказа"». He was offered a sixth order in the player's own words, played by the Narrator on the creature's turn, with the engine making any roll, one turn long, and a model call spent only when it is used. His answer: «100% поддерживаю». This page follows that shape.
- Then: «и заодно расширяем приказ как заклинание для остальных?». Read here as: the caster of the spell Command may speak a word of their own besides the five. No detail of that is accepted. It is 19.8 and questions 3 to 5.

## 19. The order in words, and Command's own word

### 19.1 Summary

A player can tell a called creature what to do in their own words: "owl, fly over, knock the lamp over and come back". The creature spends its whole next turn on it, the Narrator plays that turn inside what the creature's body can do, and the engine makes any roll. The five plain orders stay as they are, cost no model call, and are not delayed by this.

The moment a player would retell: "I told the owl to knock the lamp off the cellar stairs. It went in over the goblins' heads, I watched the die roll, and the cellar went dark. It was back on my shoulder before they stopped shouting."

The question it puts to the player: is this worth the creature's whole turn, and the order it was already following? The owl set on the goblin boss stops helping Torva when it is sent after the lamp.

One new piece carries both halves of this page: **a turn of a scripted creature that the Narrator plays**. Everything else exists on main or in an accepted design:

| Needed | Exists as | Where |
|---|---|---|
| Words on an option | `takes_words` and `submit.words`, 1 to 25 words, none naming a DC or an AC | Suggestion; protocol §4.22; `adapter/game/compelled.rs` (`keep_words`) |
| The Narrator plays a body | the `drive` wake and tool, `legal_actions.driven`, `turn_driven` | decision 0157; `table_loop/driven.rs` |
| A roll on a turn | `request_check` in a fight, on the actor's own turn, for its action | Trust the Narrator, §9 and rule I2; core's `check_as_action` (ENG-111, done). The table's half is API-130, to do; its row names the `influence` check, so a ladder check on a played turn may be PR B's to serve (19.15) |
| Typed words become an option | the mapping wake | `map_human_words` in `table_loop/human.rs` |
| The body may not harm | `own_sheet: no_attacks` and `harms` | Suggestion's effect; `systems::compelled`, `systems::charmed` |

What does not exist: on main a scripted creature never stops the engine. `advance` in `adapter/game.rs` runs it by the policy, and the table loop answers `awaiting` only for a creature with a seat (`answer_engine`). The `drive` path is reached only from `combat_turn`, a hero's turn. That is the piece to build, once, for a called creature told in words and for a foe under Command's own word.

### 19.2 Records

| Fact | Who writes it, when | Who reads it | Where the player sees it |
|---|---|---|---|
| The words of an order (on the creature's order in core; `Sheet.called[].order`). **New** | The engine, when the caller takes the option | The Narrator on the creature's turn; the caller's sheet; Dina | "Now: …" on the sheet, in the player's own words; a seat line when it is given |
| That a turn is played on words (`turn_driven`, hold `order`). The event exists | The engine, when that turn opens | The table loop, which gives the turn to the Narrator; the telling; Dina | What the creature does, as it is told |
| The two sentences of a ladder check on such a turn, and the one the roll picked. **New**, in the run folder's `transcript.jsonl`, not in the engine | The table, at the `drive` call, before the roll | The Narrator, who gets the picked one back with the roll and tells it; Dina; the run's review | The telling of that turn |
| An order that ended undone (`order_over`). **New** | The engine, when the order is let go | The caller's seat; the run report's count | One seat line |
| Command's own word (`compelled.words`, as Suggestion's) | The engine, when the save is failed | Everyone, as each of the five words is public; the Narrator on the target's turn; Dina | The table's line with the word; what the body does |

Cut, each for want of a reader in the engine: what a successful check made true of the place (19.14, the ceiling); the sentence the roll did not pick, anywhere but the transcript; a list of past orders.

### 19.3 Rules: the order in words (core)

| Id | Rule |
|---|---|
| O8 | There is a sixth order, `words`: 1 to 25 words, kept as they were given. It is offered in a fight only, on the terms of O1: the caller's turn, the entry's range, the entry's cost. A caller gives one such order on a turn of theirs (question 1). Words that are empty, longer, or name a DC or an AC are refused and nothing is spent. |
| O9 | It is for the creature's next turn only, whatever the entry. It replaces the order that stood. After that turn, or once it is let go, the creature has no order. O3 still ends it early: if the caller is Incapacitated or dead when the turn comes, it is gone and nobody is asked. |
| O10 | That turn is not played by the policy. Whoever plays it may take, in any order: walks within the creature's movement; options of the creature's own (its block's actions, Dash, Disengage, Dodge, Help, picking a thing up); and one ability check on the creature's own numbers, a scene's check or one from the DC ladder, which takes its action. Nothing on that turn comes from its default. |
| O11 | A creature that cannot attack (F2) is offered no option that harms on that turn, and the turn holds no attack roll and no damage by it. |
| O12 | The order can be let go on its turn. The creature then follows its default for what is left of the turn. Nothing paid for the order comes back. |
| O13 | A blow struck on that turn is its caller's, as any ordered blow (C6). A scene's check on it writes its deed by its caller. A ladder check writes no deed, and the turn itself writes none. |

Exceptions to accepted rules, each said once:

- **O2** ("Five orders"): six with `words`. The five are unchanged.
- **O6** ("A called creature's turn opens no prompt and asks no model"): a turn under an order in words opens a prompt that only the DM answers. Every other turn of a called creature is as O6 says.
- **T4** stands as worded: it counts the wakes of player agents and the mapping wakes, and this adds neither. **Exit row 5** ("no wake is added, with orders or without") holds for the five orders and for no order. A turn under an order in words adds Narrator wakes, counted by rule T9.
- **T5** stands: typed words reach the sixth order through the same mapping wake. The `drive` wake is an existing kind of wake, used one more time.
- **Exit row 10**: the sixteen phrases are counted as before, and 19.13 adds phrases that mean the sixth order (exit row 16).
- **§12, first line** ("a prompt for the creature's own turn, and the Narrator driving it" is out): in, for a turn under an order in words only.
- **§14, risk 1** ("five orders may be too few") is what this answers. The risk that replaces it is 19.15.

### 19.4 Giving the order

Out of a fight nothing changes and there is no option. Words about a called creature reach the Narrator as any words do, and he moves it and asks for its checks on its own numbers (F5). This page is about a fight.

In a fight the order is the caller's option `order/<handle>/words`, and it reaches the engine in three ways.

- **The human types.** "I shoot the archer, and the owl knocks the lamp over" goes to the mapping wake, as every typed line in a fight does today. The Narrator takes the hero's option and the order, in one wake. No wake is added.
- **The human taps.** The creature's group in the dock gets one more line (19.12). A tap on it takes nothing yet: the seat asks for the words with today's prompt, and what the human then writes is sent as the order, as written, with no model call (rule T8). Words that are too long get one fixed line that asks for them shorter. This is a changed reading flow, so Nina is asked before CON-165's screens are drawn.
- **An AI player calls its tool.** `submit_decision` takes `words` for an option that lists `takes_words`. It is given in the wake of the player's own turn, so no player wake is added.

The words are kept as given. The engine stores exactly what was submitted, and the caller's sheet shows it back. For typed lines the Narrator cuts the part that is for the creature and does not reword it; that half is a prompt rule, which Dina checks against the typed line (N2).

Who tells it: the Narrator, once the turn is over, as he tells any turn. The caller reads one seat line when the order is given, and one if it ends undone. If the Narrator tells nothing, the seat prints the events' own lines (§9, last row).

The suggester (decision 0165) works out of a fight, where this is not an option, so its rows and Dina's reading of them do not change.

### 19.5 The creature's turn

1. The engine opens the turn and logs a public `turn_driven` with hold `order`. The creature stays `scripted`; for this one turn the engine waits for the DM instead of running the policy.
2. The table gives the turn to the `drive` wake, the one that plays a compelled hero's body. The Narrator gets the caller's name, the words, and the body's options as the engine lists them. For a creature that cannot attack the list holds nothing that harms (O11).
3. He calls `drive`: a walk, one of the listed options, or a check, and `end_turn` when nothing more follows. A check is one of the scene's, which brings what the scene wrote, or a skill with a DC from the ladder and two sentences: what is true if it works, and what is true if it fails. The table writes both sentences down, then sends `request_check` with the creature as its actor. The engine rolls on the creature's own numbers and rules success (Rule 4). The Narrator gets back the roll and the sentence the roll picked.
4. The budget is the creature's own: its Speed once (rule V1 for a flyer), one action, which is a listed option or the check and not both, its Bonus Action if its block has one, and one thing picked up. A Dash is an option like any other, so a far errand costs the action.
5. The turn ends, the order is over (O9), and the Narrator tells the turn: the events, and the sentence that was kept.

What the engine then holds: `turn_driven`, each `moved`, each `action`, the `roll` and its `check_resolved`, a thing picked up, `turn_end`. What the run folder's transcript holds besides: the two sentences and which one stood. Nothing else is recorded, and 19.14 says what that costs.

Rules for the table, each a test with no model:

- T8. An option that takes words, tapped by the human, is not sent until they have written the words. Those are sent as written, with no model call.
- T9. On a seeded fight, a turn under an order in words adds Narrator wakes only: the `drive` wake, again after each reaction that breaks in, three at most (today's `DRIVE_WAKES`), and the telling of that turn. The wakes of player agents and the mapping wakes equal those of the same fight without it. A round with no order in words adds nothing.
- T10. While such a turn runs, the Narrator changes the engine only through `drive`; his other tools that change the session are refused. A ladder check with one sentence or none, with a sentence longer than 200 characters or holding a digit, or with two equal sentences is refused before any roll. The picked sentence goes back to the Narrator and the other never does. Both are in the transcript, and no seat event, text or player view carries either (the leak scan, with both as markers).
- T11. A turn whose wake fails, runs out of time, or ends with the body having done nothing is let go by the table before it ends: the default plays it, the caller reads the line of 19.12, and the transcript names the cause, as for any fallback.
- T12. Dina flags a turn under an order in words that is told as wounding a creature, laying a condition on one, moving one or changing anyone's roll when no event shows it; a telling that differs from the kept sentence; and kept words the player did not type. Highlights, as all her flags.
- T13. The players' frame and the list of options are the same for every seat, human or AI (decision 0156): no prompt and no table code hides the sixth order from a seat.

The Narrator's own rules, which the `dm` paragraph has to carry. N1 and N2 are measured on a live run (exit row 16); the rest are Dina's.

- N1. A line that one of the five orders carries out in full is given as that order. The sixth is for words that ask the creature for something else.
- N2. The words kept are the player's own, cut and never reworded.
- N3. On the turn: what the words ask, in their order, as far as one turn goes, and nothing else. What does not fit is not carried to a later turn.
- N4. A check only when something could go wrong and it matters. Both sentences first. The failure is a different state of things, never "nothing happens".
- N5. A sentence says what is true of a thing or of the place. It never says a wound, a condition, a forced step, or a better or worse roll for anyone.
- N6. What the creature sees on its errand is told as F5 says: what a scene keeps behind a check stays behind it.
- N7. If the words cannot be done, do what the creature can toward the same end, if its options hold such a thing ("peck his eyes out" becomes Help against him), and tell it as that. If they hold none, let the order go. Never do something the words did not aim at.
- N8. What changes in the place, somebody in it answers. When the lamp goes out, the telling shows who curses the dark (bible, Story-space 10).
- N9. What the engine or the scene holds tied, locked or held, only the engine or the scene's own check undoes. A sentence never frees a prisoner.

A warlock's Imp or Sprite is told in words like any creature. By Stas's answer 4 (§16) it obeys, and the Narrator may have it grumble in the telling. "Could not" is never "would not".

When the words are one of the five after all: at the mapping wake the Narrator gives the plain order (N1) and nothing more is spent. If they arrive as words anyway, as an AI player's may, the turn is played from the same list: a bear told "kill the archer" attacks the archer, and an owl told the same has no attack to take, so the order is let go. No rule breaks; two wakes were wasted, and the run report counts such turns.

### 19.6 A familiar that cannot attack (F2)

F2 stands on a told turn, by three fences.

1. **The list.** Core offers the familiar no option that harms (O11). The engine refuses what is not listed, so no attack roll and no damage can come from the familiar, whatever the words say.
2. **The tools.** On that turn the Narrator has `drive` and nothing else that changes the session (T10). On main he has no tool that lays a condition, moves a creature against its will or changes a roll, and this page adds none. So a check's success cannot blind, trip, disarm or shove anybody in the engine.
3. **The telling.** The sentences say what is true of a thing or the place (N5), and Dina flags a telling that wounds or hinders a creature with no event behind it (T12). This fence is a reader, not a gate.

What an improvised outcome may be: the creature is somewhere else; a thing that lies free is picked up and carried (the engine's, when the thing is the engine's); the creature's own actions, of which Help is the one that changes a roll; and something true of a thing or the place, told: a lamp on its side, a latch lifted, a bell rung.

What it may not be: damage; a condition on anyone; a creature moved, held or disarmed; a thing taken from a creature that holds or wears it; Advantage or Disadvantage for anyone; coin or a thing changing hands. "Owl, peck his eyes out" becomes Help against him, which is what an owl in his face already is.

The fence for a creature that can attack (the bag's bear, the python) is the list alone: it attacks with its own attacks, by the engine.

### 19.7 What an AI player may do with it

Recommendation: the same option for every seat, with one order in words a round for each caller.

- The engine cannot tell an AI player from the human: both are `client`. Hiding the option from AI seats would be the table's doing, and then only the human's creature would ever do a free thing. Decision 0156 wants a difference between seats to come through the engine or not at all.
- What it costs: each turn under an order in words is a `drive` wake and its telling, two Narrator wakes, on the human's ChatGPT plan. Decision 0183 rejected the Narrator playing every called creature every turn for that cost. Here it is paid only on a turn somebody asked for in words. The bound is O8's: one such order on a caller's turn, the same for every seat. The players' part says: the five first.
- What to watch: the live scene (exit row 9) counts turns under an order in words for each seat. If AI players use it most rounds, the players' part changes first; the other answer to question 1 is the fallback.

The other answer, hidden from AI seats, costs no wake. It leaves risk 2 of §14 as it was, and it makes the order in words a mark of who is human.

### 19.8 Command's own word

SRD 5.2.1 gives Command five words and no other, and core has them as five effects. A word of the caster's own is a house rule on top of the 2024 text. Its precedent is SRD 5.1 (CC-BY-4.0), where the caster may issue another command, the GM decides how the target behaves, the spell ends if the target cannot follow it, and the spell does nothing if the command is directly harmful to the target. In its words: "You might issue a command other than one described here. If you do so, the GM determines how the target behaves. If the target can't follow your command, the spell ends", and the spell has no effect "if your command is directly harmful to" the target. Rule 7 lets 2014 fill a gap only, so this rests on Stas's word.

It is the same mechanism as 19.5 and differs in these points:

| | An order in words | Command's own word |
|---|---|---|
| Who is told | A creature that answers to the speaker | An unwilling creature within 60 feet |
| First | Nothing: it obeys | The Wisdom save, at the word, as today. Made: nothing happens |
| How much | 25 words | One word |
| Whose turn | The creature's next | The target's next, and that turn only |
| Who plays it | The Narrator, by `drive` | The Narrator, by `drive` |
| A roll on the turn | One ability check, if needed | None. The save was the roll, and core refuses a check to a compelled body |
| What the body may do | Its own options; no harm if it cannot attack | Walk where the word sends it, and what its own sheet has for nothing every turn; never an attack or anything that harms, as under Suggestion |
| If it cannot be done | The order is let go; the default plays | The spell ends; the turn is the target's own; the slot stays spent |

Rules (core, but W6 to W8):

| Id | Rule |
|---|---|
| W1 | Command has a sixth variant, `word`. It takes exactly one word with the cast. No word, more than one, or one that names a DC or an AC is refused, and nothing is spent. The five variants are unchanged. |
| W2 | Its save and its length are the five's: a Wisdom save at the word, and the target's next turn only, with no save on that turn. |
| W3 | On that turn the body walks freely and may take what its own sheet gives for nothing every turn, and no action that harms (the terms of Suggestion's effect). It hands over, takes, puts on and puts down nothing, as any held body. |
| W4 | Whoever plays the turn may let the word go: the spell ends, and what is left of the turn is the target's own. The slot is not given back. |
| W5 | A word lasts one turn and changes nothing after it. Nobody yields, runs for good or changes sides because of one: those are F1 to F3 of Trust the Narrator, with their own reasons. |
| W6 | (Table.) When the wake that plays the turn fails or runs out of time, the body stands still and the turn ends, as the drive path does today. The save was failed, so the caster is not robbed by a timeout. |
| W7 | (Table.) A named person of the story who fails the save against any word of Command, the five included, remembers it: the engine writes the deed `commanded_<npc>`, by the caster, as it writes `killed_<npc>`. An unnamed guard writes none. |
| W8 | (Table.) Out of a fight nobody has turns. The save is rolled as for the five, and on a failure the Narrator tells at once what the word brings, within W3 and W5, with no `drive` wake. |

Who judges "directly harmful", and when: the Narrator, on the target's turn, and nobody at the cast. A word that would plainly hurt the one who hears it, or that cannot be obeyed in a turn, is let go (W4). The caster is told this on the option's own line before they choose (19.12), so the stake is visible when the choice is made. A player who types the whole thing never saw that line, so the first own word a player types in a game is asked back once with it, before the slot goes (Zoya: Consequence 3, cost before choice). Judging at the cast instead would need a Narrator wake at every cast, an AI player's too, and would make an own word free to try (question 4).

When Command is laid on a hero. A foe is scripted and speaks only the five, as a scripted caller gives no order (O7). So no path here lays an own word on the human's hero or on an AI player's hero from a foe, and a hero's turn under a foe's Command is what it is today: the engine follows the word, and no model is asked. If one hero lays an own word on another in a fight, decision 0157 holds as it is: the save at the word is the Resist, the Narrator drives that one turn, and the body makes no attack.

A spell cast with a higher slot speaks the one word to every target, as today. Each target that fails is one more turn for the Narrator to play.

Its own row and its own record. It shares the new piece with the order in words and nothing else: another rulebook question (a house rule over SRD 5.2.1), another owner of the mechanism (decision 0157's compelled body), and details Stas has not accepted. So it is decision 0188, and a row that waits on the Summons row that builds the played turn. Recommended home: Trust the Narrator, as one more place where the Narrator decides and the engine keeps the facts. Where it is filed is Yan's row and Stas's word (question 5g).

### 19.9 Rule 3

- **The words of an order** are the caller's and the DM's: they stand on the caller's own sheet and in no other view. They can hold only what the player knows. They may not name a DC or an AC, by the check Suggestion's words already pass.
- **Command's own word** is public, as each of the five is: it is spoken aloud.
- **The answer.** The roll of a check is shown as any check's roll, without its DC. The two sentences are the DM's, and only the telling carries the picked one to a player. The seat's line for an order that ended undone is fixed text and gives no reason, so it cannot say what the player's character could not know.
- **What the creature saw.** A told turn opens nothing by itself (N6, F5). A scene's check stays a check, rolled on the creature's numbers.
- **The words as an instruction.** They reach the Narrator as the human's words always do. What they can change is bounded by the turn's list and T10, not by what they say.
- `turn_driven` with hold `order` is public: everyone sees that the owl acts on the Wizard's word.

### 19.10 Contract (a proposal; the implementing thread makes the change under Rule 1)

Goals: (1) the order in words is an option, so no client learns a command; (2) the turn the Narrator plays uses the commands and the view a driven hero's turn uses; (3) no words and no sentence reach a view they should not; (4) additive within v1 (Rule 2), but for one enum that grows.

| Change | Type | View (Rule 3) |
|---|---|---|
| Option `order/<handle>/words`, with `takes_words: true` and `directs`; `submit.words` on it, 1 to 25 words | new option id; the field exists | as the option: its actor and the DM |
| `CalledLine.order` carries the words when the order is in words | inside a struct §7 proposes and API-139 has not built yet | the sheet's owner and the DM |
| A scripted creature with an order in words, on its turn: `awaiting` names it; `legal_actions` as `dm` gives its options and `driven{by, kind: order, words, one_turn: true}`; `submit`, `move` and `end_turn` for it are the DM's alone; `turn_driven` carries `hold: order` | existing commands and event, one more case; `CompelledKind` gains `order` (an enum grows; `check-breaking` lists it) | `legal_actions` for it: the DM; `turn_driven`: public |
| `release{actor}` on such a creature lets its order go; the policy plays the rest of the turn | existing command, one more case | DM |
| `order_over{handle, by, why}`; `why` is `undone`, `object_gone` or `caller_down` | new event | the caller's player and the DM |
| `request_check` with such a creature as `actor`, on its own turn | Trust the Narrator's "served on the actor's own turn, takes the action"; nothing new | as now |
| Command's variant `word`, with `takes_words`; exactly one word; `compelled.words` carries it on a one-turn hold | new variant; the fields exist | public, as the five |
| A scripted creature under Command's `word`: its turn waits for the DM in the same way; `release` on it ends the spell | one more case of the rows above | as above |

`order_over` also gives §9's first row its carrier. That row says the caller's seat learns that an order ended, and §7 lists no event for it. API-139 can take `object_gone` and `caller_down` for the five orders; this page needs `undone`.

No change for: `Control` (the creature stays `scripted`); the seat wire's types (the new lines are text, and the tap asks with today's prompt); the deeds' format; `request_check`'s shape. The two sentences do not cross the engine boundary: they are the table's, in the transcript, until the stake is built (19.14). `contract/protocol.md` changes in §4.22 (a scripted creature the DM plays; hold `order`; Command's own word), in the orders' section that §7 adds, and in §5 (the words of an order, `order_over`). Fixtures: exit rows 12 and 19.

Found while reading, and fixed by the same change: the table's tools do not pass `words` at all today. The Narrator's `submit` and a player's `submit_decision` send the option, targets, variant, aim and `spare` (`tools.rs`, `decision`; `agents/player.rs`, `decision`). So at the table a hero's Suggestion is cast without its course, though the engine takes one.

### 19.11 Failure

| Roll or call | Failing it brings |
|---|---|
| The words cannot be done: nothing there, too far for a turn, or harm asked of a creature that cannot harm | The Narrator lets the order go. The creature follows its default for the rest of the turn, and the caller reads one line. A bag's Bonus Action is not given back |
| The check fails | The failure sentence is true and is told. The action is spent, and the creature is where the words took it |
| The Narrator's wake fails, runs out of its 30 seconds, or ends with nothing done | The table lets the order go, with the same line to the caller. The transcript names the cause, as for any fallback |
| Words too long, or naming a number of the rules | Refused before anything is spent. The seat asks for them shorter |
| The caller falls before the creature's turn | O3: the order is gone, nobody is asked, the default plays |
| The mapping wake does not map a typed line | Back to the human with their options, as today (§9) |
| Command, the save is made | Nothing, as today |
| Command, the word cannot be followed, or would plainly harm the one who hears it | The spell ends on the target's turn, which is its own. The slot stays spent, and the caster's seat says so |
| Command, the Narrator's wake fails | The body stands still and the turn ends (W6) |

### 19.12 The seat's new lines

English first, Russian after the slash. These are the lines after Vera's read; what she read and said is in 19.16. She reads them once more in the PR that lands them.

Under the owl's lines in a fight there is one more:

> Owl: tell it what to do, in your own words / Сова: сказать своими словами, что ей сделать

The player taps it and reads:

> Tell the owl what to do on its next turn. It will do that and nothing else. It cannot wound anyone. / Скажи сове, что сделать в следующий ход. Она сделает это и больше ничего. Ранить она никого не может.

They write "fly over, knock the lamp over and come back", and their sheet then says (no line repeats the words in the story):

> With you: an owl. On its next turn: "fly over, knock the lamp over and come back". / С тобой: сова. В следующий ход: «подлети, опрокинь лампу и вернись».

They wrote more than 25 words; what they wrote stays in the field:

> That is more than an owl can keep in its head. One sentence will do. / Сова столько не запомнит. Хватит одного предложения.

The Narrator tells the owl's turn. If he tells nothing, the events print their own lines (§9, last row) and no line of this page is added.

The owl could not do it:

> The owl looks where you sent it, ruffles up and stays by you. That was beyond it. / Сова смотрит, куда ей велено, топорщит перья и остаётся рядом. Это ей не по силам.

The table could not play the turn (T11). Nobody is blamed:

> The moment passed before the owl could start. Tell it again on your turn. / Сова не успела взяться за дело. Скажи ей ещё раз в свой ход.

The bear from the bag has the same line, and a cost:

> Bear: tell it what to do on its next turn, in your own words. After that it does as it likes again / Медведь: сказать своими словами, что ему сделать в следующий ход. Потом он снова сам себе медведь
>
> The bear sways, drops to all fours and goes for whoever is nearest. Your words were beyond it. / Медведь мотает головой, опускается на все лапы и идёт на того, кто ближе. Таких слов он не понял.

The cleric has Command. Among its words there is one more:

> Command: a word you choose yourself / Приказ: придумать слово самому

They tap it, or type an own word for the first time, and read:

> One word. "Open", "Sit" and "Silence" will do. A word that would make them hurt themselves, or that cannot be done in a few seconds, is lost together with the spell. / Одно слово. Годятся «Открой», «Сядь», «Молчи». Слово, от которого человек сам себе навредит или которое за несколько секунд не исполнить, пропадёт вместе с заклинанием.

They wrote two words:

> One word only. The spell carries no more. / Только одно слово. Больше заклинание не унесёт.

The guard fails to resist. The Narrator tells what he does on his turn; until then the seat prints:

> "Open!" The guard's hand is already moving. / «Открой!» Рука стражника уже тянется сама.

The word could not be obeyed:

> The guard blinks and is his own man again. The word could not be obeyed, and the spell is gone. / Стражник моргает и снова сам себе хозяин. Исполнить такое слово нельзя, и заклинание потрачено.

### 19.13 Seven phrases Stas would type, and what each becomes

| He writes, in a fight | It becomes | Then |
|---|---|---|
| «Сова, подлети, опрокинь лампу и вернись» | The order in words, kept whole | On the owl's turn: a walk to the lamp, a Dexterity (Sleight of Hand) check on the owl's numbers for its action, a walk back with the movement left. It works: the lamp is on its side and out, told. It fails: the lamp stands, and the owl is back. Two Narrator wakes |
| «Сова, отвлеки вожака, пока Торва бьёт» | `help` against the boss, one of the five (N1) | As the accepted design has it. No wake |
| «Сова, выклюй ему глаза» | `help` against him | An owl has no attack and a check blinds nobody (19.6). It is told as the owl going for his face. No wake if the mapping wake sees it; two if it arrives as words, with Help from the list |
| «Медведь, выломай дверь в погреб» | The order in words, for the bag's Bonus Action | On the bear's turn: a walk to the door, a Strength (Athletics) check on the bear's numbers. It works: the door is down, told. Then it is its own bear again |
| «Кот, принеси ключ со стола» | The order in words | If the key is a thing the engine holds, the cat walks, picks it up and walks back with it, all by the engine; it changes hands after the fight. If the key is only in the scene's text, one check, and the telling has the cat at your feet with it |
| «Приказ стражнику: Открой!» | Command, a word of your own | The guard saves. Failed: on his turn he walks to the gate, and the telling has him open it. No roll on that turn. The gate is open in the telling and in the Narrator's notes (19.14) |
| «Прикажи ему: убей вожака» | Command, the word «Убей» | Under a word the body has no attack (W3), so the word cannot be followed: the spell ends on his turn and the slot is spent. The option's line said so before the choice |

### 19.14 The ceiling, and what is out

**The ceiling.** An order in words changes the engine only through what the creature's body can already do: where it stands, what it carries, its own actions, one roll. What a success makes true of the place is told, and kept in the transcript and the Narrator's own notes, like every improvised outcome out of a fight today. So when the lamp goes out, the scene's `light` does not change and nobody's roll does. A player who expected the goblins to shoot worse in the dark will see that they do not. The engine has one ambient light for a scene, set by the scene file, and no command changes it. Closing this takes two things this page does not build: a typed effect the Narrator may set (the light first), and the engine keeping a check's outcome, which is the stake (`docs/design/stake-before-the-roll.md`, Proposed, parked in `tasks/cards-become-scenes/milestone.md`). It is question 2.

Out:

- An order in words out of a fight as an option: the Narrator already takes those words (F5).
- An order that lasts more than a turn, or an errand carried over turns.
- A foe's or an NPC's order in words, and a foe's own word in Command: a scripted caller speaks only what the engine gives it (O7).
- A scripted creature under a hero's Suggestion. Today it resists or stands still, and the Narrator tells its course. The played turn of 19.5 would serve it; it is not taken here.
- Handing a thing over in a fight: `give` is out of a fight only, so what a creature fetched it carries until then.
- The engine's record of the two sentences: the stake's.

### 19.15 PRs, cost, risks

The list, in order. Row ids, sizes and prices are Yan's.

| PR | Repo | Lands | Waits on |
|---|---|---|---|
| A | core, `core/summons-<id>-order-in-words` | O8 to O13: the sixth order, its one turn, the step that says "as told", no harm from one that cannot attack, letting it go; a test for each | ENG-121, merged |
| B | table, the pin and the wire | The pin after A, as its own PR (Rule 5). 19.10's rows for the order: the option, the played turn of a scripted creature, `release`, `order_over`, the words on the sheet; the fixture of exit row 12 | API-139; A. For the check on the turn: API-130 if it serves a ladder check in a fight; if it serves `influence` alone, or lands later, this PR serves `request_check` on a played turn |
| C | table, the loop and the agents | The loop gives a scripted creature's played turn to the `drive` path; `drive` takes a check with its two sentences; `words` on the Narrator's `submit` and the players' `submit_decision`; the tap that asks for words; the `dm` paragraph (N1 to N9) and the players' sentence; the lines of 19.12 with Vera's answer; Dina's check; T8 to T13; the run report's count | B; AGT-228 |
| D | nat20-app | The dock's one more line and the asking state, in CON-165 if its screens are not drawn yet, else on top of it. Nina first | C; CON-165 |
| E | table, live | Exit row 16, inside AGT-229's run if that has not been played, else one more small run | C; AGT-229 |
| F | core, `core/<box>-<id>-command-own-word` | W1 to W5: the variant, its effect, one word on a one-turn hold (W7 and W8 are the table's, in G) | Stas's answers 3 and 4 |
| G | table | The pin after F; 19.10's two Command rows; the loop plays a one-turn hold that has a word by `drive` and follows the five by itself as today; W6; the Command lines with Vera's answer; W7 and W8; the fixture of exit row 19. The quarantine clerk's `remembers` line for W7 is a small studio PR | B, C; F |

Cost: the order in words is 5 pieces, 6 PRs with the pin: 1 core, 3 table, 1 app. Command's own word is 2 pieces, 3 PRs with its pin. One line in the studio, for W7. None of the accepted 15 PRs changes or waits: the five orders land as planned, and this follows API-139 and AGT-228. Stas owes the answers of 19.17, one more look at the dock's line with CON-165's screens, and the count of exit row 16.

Risks.

1. **The telling promises more than the engine holds.** This is the one most likely to sink it: "I knocked the lamp over and nothing changed" is the order in words felt as a corridor. Cheapest test: exit row 16's seven phrases, with Dina's T12 on each; the count of told turns whose telling claimed an effect no event shows goes to Stas with question 2.
2. **The mapping wake sends too much to words, or nothing.** Too much costs two wakes a phrase; nothing leaves the lamp where it was. Exit row 16 counts both ways.
3. **AI players use it every round.** O8 bounds it to one a round for each caller; the live scene counts it.
4. **A played turn is slow.** A `drive` wake may take up to 30 seconds. The human waits on an owl. The live run reports the time of each.

Not checked: how long the telling wake after a played turn takes on a called creature that acts right after its caller.

Exit rows, added to §15. Each names its lowest layer (decision 0080).

11. O8 to O13 each have their test: core test, no model.
12. A fixture replays a familiar told in words: the turn waits for the DM, a walk, a check on the familiar's numbers, the end, and no order after it; a second turn let go, which the default finishes; words of 26 refused with nothing spent: conformance fixture, no model.
13. T8 to T11 and T13 pass: table test, no model.
14. The leak scan is clean with the words of an order and both sentences as markers: table test, no model.
15. T9's count on a seeded fight: table test, no model.
16. The seven phrases of 19.13 and five more of the same kinds, typed at a seeded fight, each become what 19.13 says; Dina's T12 on each played turn; the counts are in PR E's body and Stas has read them: a live run smaller than the exit run, then a person.
17. Vera has read 19.12, and the lines as merged carry her answer: a person.
18. W1 to W5 each have their test: core test, no model; W6 to W8: table test, no model.
19. A fixture replays Command's own word on a scripted foe: the save failed, the turn waits for the DM, a walk, no attack on the list, the end; a word let go, and the rest of the turn the foe's own; two words refused with nothing spent: conformance fixture, no model.

### 19.16 Zoya and Vera

**Zoya** (2027-01-02, the rows of Wend's board this page touches), verbatim:

> **1. Debts.** Commanded person: one deed. The engine writes `commanded_<npc>`, by the caster, when a named person fails the save, for the five words too. First reader: the quarantine clerk. His notes already say whoever he charms "knows it afterwards, and he writes that down too". It needs one `remembers` line, through Vera. An unnamed guard needs none. Town: none. Only those who saw react (Consequence 2), off the same deed. Order in words: none. A gate or door that matters has its scene's ending. Silent: a street has no turns. The draft never says what an own word does out of a fight, and these gates mostly stand there.
>
> **2. The bible.** The lamp breaks nothing if somebody in the room answers the dark (Story-space 10). N1 to N7 don't ask for that. Add it. Five phrases pass. Two don't: «Убей». "The option's line said so before the choice" is false for a typed line: he never saw it. Cost before choice (Consequence 3). Show that line once, before the slot goes. «Выклюй ему глаза». It becomes Help, yet N7 says "Never do something else in their place". […] I keep 2A [Help stays]: the player's lead gets an answer (Story-space 10).
>
> **3. I refuse.** "A rope gnawed" (19.6) as a told outcome. Wenna's rope is the engine's. Told free and still tied, she is a rescue that didn't happen (Guardrail 1). What the engine ties, only the engine unties. "It could not do that" when the wake timed out (T11). The owl could; the table couldn't. Give that case its own line, blaming nobody. 0188 without the deed. A person whose will was taken and who remembers nothing is furniture (World 3).

All of it is taken: N7 reworded, N8, N9, W7, W8, the line for a turn the table could not play, and the line shown once to a player who types an own word.

**Vera** (2027-01-02, the lines alone, before the changes). Where she became a passenger: "Nowhere with the owl or the bear. I was choosing all the way. I wavered at 'Write one word. If it would plainly hurt the one who hears it, or cannot be obeyed, the spell is wasted.' There I can lose something by guessing wrong, and I can't tell a good word from a bad one. The first time I would try. After one 'The spell is spent' I would go back to the ready-made words and press those. I would not close the laptop." Where it got dull: "I read my own sentence twice, one line under the other." What made her smile: "That is more than an owl can keep in its head"; «Потом он снова сам себе медведь»; «Больше заклинание не унесёт». Where she stopped believing: the English bear that shakes its head ("a person in a bear suit declining"); the owl that circles in a low room, when she "had told it to come back, so for a second I thought it had done what I asked"; "Your owl does as it was told" ("nothing moves here. I asked for a lamp to go over and waited for the glass, the dark, somebody swearing. I got a report"); "Your word takes hold of the guard" ("I see the word but not the man"). She also heard a promise in «Приказ: своё слово».

Changed for her: three sample words on Command's line, the words printed once, and every line she named. Kept: that a bad word costs the spell (question 4).

### 19.17 Decisions for Stas

1. **Does every caller get the order in words, AI players too, with one such order a round for each caller?** Recommendation: yes. The other answer, hidden from AI seats, costs no wake; it makes a free deed by a creature the mark of the human's seat, against decision 0156, and leaves the AI players' familiars as quiet as §14's risk 2 fears. Yes costs up to two Narrator wakes for each such turn.
2. **A success on a turn under an order in words is told and kept in the run's transcript, and changes no number in the engine: the lamp goes out in the story, and nobody's roll changes. Accept that for now?** Recommendation: yes, with Dina counting the turns that claimed more, and the first typed effect chosen from that count. The other answer is a typed effect now, the scene's light first: one more command for the Narrator and the first half of the stake, about two more PRs, and it opens the door Milestone 3's D2 and decision 0182 keep shut on purpose, a Narrator who changes rolls.
3. **Command's own word: in, as a house rule over SRD 5.2.1, with no attack under it?** Recommendation: yes. One word, the save first, one turn, the body walks and does what is free and harmless. The other answers: five words only, which builds nothing and leaves «Открой!» impossible; or the body's whole sheet, where «Убей!» becomes the one correct word and the five die.
4. **A word that is harmful or cannot be followed ends the spell on the target's turn, and the slot stays spent, said on the option's line before the choice?** Recommendation: yes; it is SRD 5.1's way and it keeps the five words the safe choice. The other answer, judged at the cast with nothing spent, needs a Narrator wake at every cast of an own word and makes it free to try, so it is tried every time.
5. **Rules this page follows where CLAUDE.md and the SRD are silent; say no to any.** (a) Out of a fight there is no order in words as an option: the Narrator takes the words as he does today. (b) An order in words replaces the standing order and leaves none behind it. (c) The words of an order are the caller's and the DM's to read; Command's own word is public, as the five are. (d) A foe speaks only the five, so a hero is never held by an own word unless another hero laid it. (e) The two sentences of a check are kept in the table's transcript, not by the engine, until the stake is built. (f) Under a word nothing changes hands and nobody yields for good. (g) Command's own word is decision 0188 and a row of Trust the Narrator, after the Summons row that builds the played turn.

## Sources

- SRD 5.2.1 (CC-BY-4.0): Command, Suggestion, Find Familiar, Bag of Tricks. SRD 5.1 (CC-BY-4.0): Command, as precedent, quoted from the SRD 5.1 text in the 5e-bits database.
- Fork at ca626936: `core/src/components/called.rs`, `core/src/systems/called/{orders,turn}.rs`, `core/src/systems/compelled.rs`, `core/src/components/effects/compelled.rs`, `assets/registries/spells/command.json`, `assets/registries/effects/spell/{suggestion,command_halt}.json`.
- This repo at 2e0a9b34: `crates/nat20-table/src/table_loop/{driven,human,mod}.rs`, `crates/nat20-table/src/tools.rs` (`drive`, `decision`, `request_check`), `crates/nat20-table/src/agents/{dm,player}.rs`, `crates/nat20-api-server/src/adapter/game.rs` (`advance`, `scripted_action`), `adapter/game/compelled.rs`, `contract/protocol.md` §4.3, §4.19, §4.22, `prompts/briefing.md`.
- `docs/design/summons-design.md`, `docs/design/trust-the-narrator-design.md` (I2, I5, F1 to F4), `docs/design/tier-one-in-the-world-design.md` (C3, C9, C10), `docs/design/the-godmother-system-design.md` §7.3, `docs/design/stake-before-the-roll.md`; decisions 0083, 0156, 0157, 0165, 0182, 0183.
