# The clerk's own lines, and the suggester at the book: design

- **Status:** Proposed (2027-01-02). How far the clerk is freed is decided: all of §4 (Stas, decision card in the project thread, 2027-01-02, "Все его реплики"). Questions 2 and 3 of §10 stand on Claude's advice until he says otherwise: he has seen both and answered neither. Nothing here is built, and no row is written before Stas's yes to the design. Decisions: [0189](../decisions/0189-the-clerk-says-his-own-lines-and-the-table-keeps-the-form.md), [0190](../decisions/0190-after-the-clerks-line-the-suggester-offers-the-replies.md).
- **Asked for by Stas** (2027-01-02, in the book with a hero he had named «Уизли», under the line «Уизли Второй. Долги остались от первого»): «А как насчет больше свободы для нашего Клерка?» ("How about more freedom for our Clerk?"), and seven minutes later: «Еще своими словами не работает и добавить поддержку подсказчика» ("Also own words don't work, and add support for the suggester").
- **Changes:** `creation-and-prologue-design.md` §4.1 ("A written answer gets its written line", the questions said as written, his two written questions), §4.2 ("Written lines") and §4.3 ("After every 'but' the screen offers one written objection"). His leave to join two questions (§4.1) goes: it was never built, and a move asks one field. Decision 0147 stands: the answers to his questions stay his.
- **Not in it:** the own words that did not leave the phone that day. The phone had lost the table (it changed networks at 13:31, and the words were typed at 13:36), so nothing in the book refused them. The own-hero thread owns that.

## 1. Summary

The clerk says his own lines: on every answer, and when he asks. The table keeps the form: seven fields, the ids behind them, the hero's own words as they were said, the one strike, the length of a line and the words nobody says. After each line of his that can be answered, the suggester of the scenes writes three things this hero might say back.

The retelling: "I typed 'Weasley'. He didn't make me Weasley the Second, as he makes everybody. He had something to say about that name, and under it stood three things I could answer him with. I wrote my own."

## 2. What holds the clerk today (main 4846af8)

On a visit with the model, these lines are the book's (`arrivals/lines.json`), the same for every hero:

| Moment | What is said | In the code |
| --- | --- | --- |
| The name, tapped or typed | "Good name. It owes money in three taverns already. {name} the Second." and its one objection, "I've never even met the first {name}." A hero typed as "Cornelius the Second" is written "Cornelius the Second the Second" | `Visit::answer_name` always says `fields[0].line`; no model turn writes it |
| Each of the seven questions | the written question | `Visit::between` says `fields[i].ask` |
| He, she or they | "Just as you say." | `answer_offered`, `answer_written` |
| A species or trade from the unfolded list ("Someone less common.", "None of these.") | its written line and objection | `answer_written` |
| His own questions | three written ones, to a Wizard, a Fighter and a Paladin; nine other trades are asked nothing | `questions` in the book, `clerk_moves` |
| The frame | "I ask, you answer.", "That you?", "Sign.", the reading, "Struck.", "Don't ask for a second.", "Come back and tell me how it ends." | `moments`, `pen` |

His already (decisions 0121, 0147, CON-90): the answers the screen offers to a question, his line on a tapped answer and on own words, the description's two lines, the arms, the build.

After his line the screen offers «Промолчать», the field, and a written objection only where the line before it was written. On the model that is the name and nothing else. So the one place where the game is to answer him back shows no example of it, except the same one for every hero.

## 3. What the suggester adds to decision 0147

Decision 0147 took the scenes' component, not the scenes' suggester. The clerk himself writes the answers to his question, in the turn that picks it, and they reach the phone as the seat's `suggest` rows. That stays: each answer carries an id the build reads, and it arrives with the question.

What nobody writes for this hero is the reply to his line. This design gives that to the suggester (`suggest.rs`, `prompts/suggest.md`, AGT-181): a second agent, who reads only what the page shows and writes in the hero's voice.

## 4. The rules

**His own (the model's):**

| Rule | |
| --- | --- |
| F1 | His line on every answer is his: on the name, tapped or typed, and on a species or a trade taken from the unfolded list, as on everything else already. The name nearly always gets a "but", and a species, a trade or a past gets one when he has a line (own-hero design §4.3). A name claims nothing, so what he adds to it falls on a namesake or on the town, never on the hero. |
| F2 | How the hero is spoken of gets no line of its own. His next question may nod to it. Own words there are still read for the book's word, and words that name none are still noted and asked again. |
| F3 | He asks each question in his own words: one question a turn, about the field of the move he chose, in up to three sentences, so that a first-timer knows what kind of answer is wanted. The book's written question is the measure of plainness, not a text to repeat. Until the book knows he or she, a Russian line of his gives neither away. |
| F4 | He may ask a question of his own to a hero of any trade: at most two in a visit, before the description, about the hero's life and never about a rule, and only when the entry does not tell him which way a pick should go and the trade's lists leave a real choice (the table shows him those lists, as it does for the build). He writes three answers to it. His reply is no observation. The Paladin's oath is not touched: its question, its answers and the copy word for word stay written. |

**The table's (code, as now):**

| Rule | |
| --- | --- |
| K1 | Seven fields are filled before "Sign.", whatever the road to them. An answer fills the field of the move he chose, whatever his words were. |
| K2 | A species, a trade, an origin and a pronoun are ids from the book's lists, and the build reads the ids. |
| K3 | The hero's own words are kept as said: on the page, in the hero's own account, at the reading and in the entry. A name is one line of at most 60 characters. |
| K4 | The species word and the line of what the hero carries are written by the table. |
| K5 | Which way a line cut (favour, neutral, against) decides whether it is an observation. The reading is put together by the table from what was said and written, not told again by the model. One observation may be struck, any one. |
| K6 | Every line of his passes the hard rules: one line, at most three sentences and 320 characters, none of the words on the table's list (`NEVER` in `agents/clerk.rs`). A line that breaks them is refused once, and he may say it again within the turn. The rest of his never-list (a god, a creature's kind, a number from the rules) rests on his prompt, as now. |
| K7 | The frame stays written (§2, last row): it is the same at every visit on purpose, and two of its lines are promises the game keeps ("one strike", "come back"). |
| K8 | The written book stays whole. It is what the screen says when a turn of his fails (§6), and what a visit with no model plays. |

**The suggester at the book:**

| Rule | |
| --- | --- |
| S1 | After each line of his that can be answered (a "but"), the suggester writes three short lines this hero might say back, each a different way, or nothing. |
| S2 | It is not the clerk. It has its own prompt (a part `# book` of `prompts/suggest.md`; the scenes' part is not touched), a session of its own per line, and it reads what the player's page shows and nothing else: the form so far, the hero's own words, his last lines, and the rows it offered before. |
| S3 | The rows come as at a scene: `waiting` right after the ask, then the rows or none, within 15 seconds. They never hold the ask up, and rows that come after the answer are dropped. |
| S4 | A row that is sent, changed or not, is the hero's own words. It goes into the hero's own account, and the clerk answers it as he answers anything typed. He never sees that it was offered. |
| S5 | «Промолчать» stays a button. The written objection is offered only after a written line (a fallback, or a visit with no model), and then no rows are asked for. |
| S6 | What was offered, seen, tapped and sent is written to `suggestions.jsonl`, as at a scene (decision 0165). |
| S7 | A row denies his line, questions it, or turns his own words. It never gives the hero a new past, kin, crime, debt, enemy, oath or belonging, a feeling, a motive or a confession; it changes nothing the book already holds; it does not ask for the strike or speak of the reading; it calls him nothing but "clerk". Until the book knows he or she, a Russian row gives neither away. A sent row cannot be struck and the build reads it, so a tap agrees only to what the row plainly says (Zoya, §11). |

**What his prompt must now say.** These held because a line was written by hand (Zoya, §11). Once the line is his, his prompt carries each:

- Trouble over a name, a people or a trade falls on the town or a namesake, never on the hero's character.
- A name out of somebody's book is only a name: no nod to where it comes from.
- He looks up at "What are you?" and nowhere else; the description is his to write, so he announces it and does not ask for it.
- The question about the one thing asks what the hero is remembered for, never a wish.
- His nod to he or she never doubts it and never answers back.
- A people's origin stays a hook, and whoever a Warlock borrowed from is never named.
- Nothing of the Mill is said at the book.

## 5. How a turn runs

```
player answers ──► table files the answer (K1-K3)
                     │
                     ├─ typed name ──► clerk `name`: the name, his line, its kind   (one call)
                     ├─ pronoun   ──► no line (F2)
                     └─ anything else ──► clerk `say`: his line, its kind
                                            │
                    neutral ◄──────────────┴──────────────► favour / against: an observation
                       │                                        │
                       │                          `book` ask: the field, «Промолчать»
                       │                          suggester call starts as his line stands
                       │                          `suggest` waiting ─► rows | none   (S1-S3)
                       │                                        │
                       │                          a row or own words ─► clerk `say` again
                       ▼                                        ▼ «Промолчать»
            clerk `choose`: the move, his words for the question (F3), the answers (0147)
```

What changes in his tools:

| Tool | Today | After |
| --- | --- | --- |
| `choose` | `move`, `answers` | `move`, `ask` (his words for the question; required with a field's question and a question of his own, refused with "Sign."), `answers` |
| `name` | the name alone | the name, and his line on it with its kind |
| `say` | his line on own words and tapped answers | the same, asked also after a tapped name and a pick from the unfolded list |
| moves | `ask:<field>`, `own:wizard_words`, `own:fighter_hands`, `own:paladin_word`, `sign` | `ask:<field>`, `own` (his own question, F4), `own:paladin_word`, `sign` |

The suggester reuses `ask_rows`, `rows_of`, the 15 second limit and the seat's `suggest` message as they are. New for the book: its message (the page instead of a sheet and a scene), its prompt part, its place in the visit's pack, and the clerk's never-words as its guard.

The app's book page shows rows only once they are there (`Book.swift`). It gains the dock's waiting stripes while the state is `waiting`. No new screen and no new control.

Contract (Rule 1): the seat's types do not change. `contract/protocol.md`'s paragraph on the book says what is new (rows after a "but" with their three states; the visit's run folder), with a fixture and a line in `contract/CHANGELOG.md`.

## 6. When a turn fails

His calls run on the player's phone, so a lost line in the middle of a turn is an ordinary case. A turn is tried once more on a lost connection (as now), and then:

| What failed | The screen says |
| --- | --- |
| his words for a question | the book's written question |
| his line on a name | the written namesake line, with its written objection |
| his line on a pick from the unfolded list | its written line and objection |
| his line on own words or a tapped answer | his pen word alone (as now) |
| the suggester's rows | none: the field and «Промолчать» |

The book always closes, and the player is never told that a line was the book's.

**The visit keeps a record.** Today a visit has no run folder and no tape, and a turn that falls back leaves one line on the server's console. With his lines the model's, nobody could read afterwards how he did. A visit on the model gets a run folder like a game's: the seat's tape, what each agent read, `suggestions.jsonl`, and each turn of his with whether the book stood in and why. Run records stay out of every repo, as always. The record is for reading, not a save: a visit still ends when the server stops (§12).

## 7. What it costs

Counted from the code path, not measured:

- Calls the player waits for: one more for a tapped name, one for a pick from the unfolded list. A typed name stays one call, the pronoun costs none, and a question and its answers stay one call. A visit has about fifteen today.
- Calls nobody waits for: one by the suggester for each "but", about four to eight a visit, on the model and effort of a human's table (decisions 0166, 0172).
- All of it is on the player's own ChatGPT plan, as the rest of the visit.

Not measured by this thread: how long a turn of his takes. He runs on `live::MODEL` at medium, not on the model of a human's table. Exit row 6 measures it; this design does not move him.

## 8. Checks

**Scope litmus: what Stas types at the book.**

| He types | Today | With this design |
| --- | --- | --- |
| «Уизли» | «Уизли Второй. Долги остались от первого», as for every hero | a line on this name |
| "Call me Cornelius the Second, please" | "Cornelius the Second the Second" | a line on this name |
| «Сам ты второй! Я Уизли единственный» (after his line) | his own answer already; it argues with a written joke | the same, on a line that was his |
| «Она, но это не твоё дело» | "Just as you say." | written "she"; his next question may take it up |
| nothing: he looks at the screen after a line | «Промолчать» and an empty field | three things to say, «Промолчать», the field |

**Would Vera get through this alone?** Yes, and more easily than today, if exit row 7 holds. She learned to argue from the offered objection alone (reads r13, r14), and on the model that objection is now offered once in a visit. The risk is F3: the written questions were worded so that a first-timer knows what to answer. The rows under each question still show it, and the written question stays the measure. It is a litmus test, not a verdict.

**Read by Zoya** (2027-01-02): see §11.

**Not read by Vera.** This design holds no new line a player reads; the lines are the model's. Her read is exit row 7, on whole visits, side by side. Decision 0147 still owes the same read.

## 9. How it would be built

No rows yet. In this order, each its own PR, and each step plays without the next:

| # | Where | What | Size |
| --- | --- | --- | --- |
| 1 | table | The visit's record (§6) | S |
| 2 | table | F1 and F2: his line on the name and on a pick from the unfolded list; the pen word after the pronoun goes | S |
| 3 | table | F3: his words for the questions | S |
| 4 | table, then nat20-app | S1 to S6: the suggester at the book; the waiting stripes on the book page | M, S |
| 5 | table | F4: his own questions to any trade | M |

Exit rows (decision 0080: each names its lowest layer):

| # | Row | Lowest layer |
| --- | --- | --- |
| 1 | With a scripted clerk, his words for a question and his line on a name are what the visit says; a line that breaks K6 or a failed turn gives the written one; "Sign." is never offered while a field is empty | a test with no model |
| 2 | A hero typed as "Cornelius the Second" is written so once | a test with no model |
| 3 | A visit with no model plays as it does today, line for line | a test with no model (the arrivals fixture) |
| 4 | With a scripted suggester, a "but" gets `waiting` and then rows or none; a row sent is in the hero's own account; rows after the answer are dropped; after a written line no call is made | a test with no model |
| 5 | A visit on the model leaves a run folder that `nat20-dev suggestions` reads | a test with no model |
| 6 | Ten visits on the model, five in English and five in Russian, with typed names: no two lines on a name alike; every question asks its own field; no more than one turn in ten falls back; the time of each turn is reported | a live run smaller than the exit run (`nat20-dev clerk`) |
| 7 | Vera reads whole visits side by side, today's and the freer one's, and Dina reads the suggester's rows (`/dina moves`) | a person (Vera), on the visits of row 6 |
| 8 | Stas makes a hero on his phone | a person |

## 10. Questions for Stas

1. **How far is he freed?** Answered by Stas on the card (2027-01-02): (a), all of §4: his line on every answer, his words for the questions, his own questions to any trade. Not taken: (b) his lines and his questions, with his own questions left as the three written ones; (c) only the name. It is built in the order of §9, so that it can stop after any step.
2. **Who writes the replies after his line?** The suggester of the scenes (this design), or the clerk himself in the same turn as his line (cheaper by one call, and he would then write both sides of the argument). Claude's advice: the suggester. Not yet Stas's word: the design stands on it, and it is one step of §9 to change.
3. **Does the frame stay written?** "I ask, you answer.", "That you?", "Sign.", the reading, "Don't ask for a second. The ink's not mine to waste.", "Come back and tell me how it ends." Claude's advice: yes, all of it. Not yet Stas's word: the design stands on it, and freeing a line of the frame later is a change to one rule (K7).

## 11. Zoya's read

Zoya read the draft against the bible, the clerk's prompt and the own-hero design (2027-01-02; her page is quoted whole in the PR). No rule breaks the bible outright. Five needed a fix, and the draft took all five: what he adds to a name never falls on the hero (F1); a species or a trade gets a "but" only when he has a line (F1); the leave to join two questions is named as gone (Changes); his own question keeps its condition (F4); K6 claims no more than the code's list. Her list of fences that held only by hand is in §4, and her bans for the suggester are S7.

Her board check: nothing is added. "The other column" stands while the leaving line stays written (K7). The first namesake shrinks to the fallback and the visit with no model. The marks he leaves are still the Narrator's to play. The written lines on eight of the new trades are setups whose pay-offs are owed (`new-trades-design.md`, the board rows), and a line of his own may not say them. That is already so when his own row offers the trade (0147). Her advice: hang those pay-offs on the trade, not on his line, since that survives any wording. She was unsure of one thing: she found no single board file for Wend and read `deeds.md`, the own-hero design and the new trades' rows instead.

## 12. Not in this design, and what would reopen it

- **His line and his next question in one turn.** It would make a visit faster, and it needs the "but" thought through again: the table would no longer know whether typed words answer his line or his question.
- **The suggester writing the answers to his questions as well** (decision 0190, option D). Reopen it if Vera's owed read says his answers sound like him.
- **His guess of he or she from a name.** The book makes it only for its own three written names, so on the model it never happens. His leave to guess (own-hero design §4.1) stays as it is written.
- **The clerk's model.** Measured in exit row 6, moved only by a decision of its own.
- **Where the new trades' pay-offs hang** (§11): on the trade or on his line. It is open since 0147 and belongs with the new trades' rows.
- **A visit that goes on after the server stops.** An open book is held in the server's memory only, so a stop loses it: on 2027-01-02 an update of the table on Stas's Mac lost his half-written hero. The record of §6 does not bring a visit back. It holds what a return would stand on, every line said and every answer given in order, and a freer clerk makes that the only way back, since his lines can't be written a second time the same. Whether a visit should return, and how, belongs with the thread that builds the own hero.
- **Anything after "Sign."**: the build, the face, the doodle.
