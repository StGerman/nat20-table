# Your own hero, and the road to the Mill

Status: Accepted (Stas, 2026-12-14 21:18Z: his go for the milestone covers the design and decisions 0119 and 0121). Rows: `tasks/own-hero/`, scope `docs/scope/your-own-hero-scope.md`.

This document states the rules as they stand after the thread of 2026-12-10. It is not a record of how they were reached: the round-by-round record, with every withdrawn mechanism, is this file's history up to commit `d3fa7a9`, the Decision paragraph of 0119, and the PR's comments, where Vera's, Zoya's and Lev's pages are quoted in full. Unless §9 says otherwise, a rule here is Stas's decision in that thread.

## 1. What this is

Stas: «А давай подумаем над созданием персонажа и онбордингом-обучением, что-то типа кампейна до мельницы, где мы прокачаем героя до третьего уровня.»

Three linked things:
1. **The player makes their own hero** in a visit to a clerk who writes them into a book. The visit is a funny game of "Yes, but": the player says who the hero is, the clerk writes it down exactly and adds his own observation. It must hook the player; it is not a balance mechanism.
2. **The first hour teaches the game without a tutorial screen.** Nobody explains rules, in the tower or after it. The player learns what can be done from the answers the screen offers.
3. **A short prologue before *The Silent Mill*** takes the hero from level 1 to level 2 and gathers the company; the Mill's end brings level 3.

## 2. What it changes in scope

| Rule today | Where | After this design |
| --- | --- | --- |
| Character creation is out | `CLAUDE.md` Scope, demo scope §5, living-world scope §4 | **In**, for the human's hero |
| Level-up is out | demo scope §5 | 2 → 3 is in since Milestone 9 (decision 0060). This adds **1 → 2** |
| Long rests are out | demo scope §5 | In since Milestone 9. Nothing new |
| Vision and darkvision are out | demo scope §5, living-world scope §4 | **In**: light and Darkvision, the cut of §5 |
| Hide and Stealth are out | demo scope §5, living-world scope §4 | **Still out.** The halfling's Naturally Stealthy and the Hide half of the goblin's Nimble Escape are written on the sheet in words and do nothing |
| "SRD is the world, no exceptions" (bible, Stas 2026-11-06) | storytelling bible, Why | Four species of our own, each asked for by Stas and each built only from SRD pieces: goblin, kobold, hobgoblin, satyr (§4.7) |

The demo scope is frozen and stays so. A new scope doc (`docs/scope/your-own-hero-scope.md`) needs Stas's agreement before rows; `CLAUDE.md`'s Scope gets one line pointing to it.

## 3. What exists (main 61274d8, core pin a17ac1f)

- **XP and level-up run end to end** (protocol §4.14, Milestone 9): fights award SRD XP, `level_up` / `answer_level_up` walk core's prompts with a `recommended` pick; the roster carries level, XP and picks between sessions.
- **Levels today:** all four pregens (Bren, Kit, Ilsa, Torva) are **level 2**, and *The Silent Mill* is budgeted for four level 2 characters (demo scope §3). Level 3 is built in core for all four classes, one subclass each.
- **Level 1 builds:** the pregen loader builds a character from level 1 up through core.
- **What core has to make a hero from:** classes Fighter, Cleric, Wizard, Barbarian; species **Human and Dragonborn only**; backgrounds Acolyte, Criminal, Sage, Soldier, **only Soldier working** (the other three carry a placeholder feat: Alert and Magic Initiate are missing).
- **XP is only for fights.** SRD 5.2.1 puts level 2 at 300 XP per character; XP is "awarded by the Game Master" for overcoming challenges and completing adventures.
- **Where a hero lives:** decision 0116's `characters/<id>/` (`build.json`, `character.md`, `face.jpg`); who sits is the table's choice.
- **The freeze** (0118): table code lands in Rust, after the cutover (about late January).

## 4. The arrivals book: making the hero

### 4.1 The visit: a form that must be filled, and a clerk with leave

Every ship into Saltmouth Firth waits under the harbourmaster's tower on Cork Island, and every stranger the town's lighters carry up the firth is written into the arrivals book there. The hero's first page is that book, in the title-page layout picked for sign-in (T2). The clerk speaks to the hero on «ты».

He opens with one sentence and nothing more: "I ask, you answer." / «Я спрашиваю, ты отвечаешь».

**The form.** Seven things are in the book before he says "Sign.", whatever the road to them:

| # | The field | How he usually asks (EN / RU) | The screen offers | Writes |
| --- | --- | --- | --- | --- |
| 1 | name | "We'll start with the name. It's what you'll be called." / «Начнём с имени. Так тебя и будут звать». | own words, or 3 short names | `names` |
| 2 | he / she / they | "How should the story speak of you?" / «Как о тебе рассказывать?» When the name makes it plain, he writes it with a joke and does not ask: "I'll put 'she', same as the first." / «Пишу „она“, как первую». | he / she / they · «он» / «она», or own words (Stas, 2026-12-19: «Тут лучше фритекст всё-таки»): he takes the book's word out of them, the page keeps the short word and the words go into the hero's own account; words that name none he notes and asks again; after his line, "Put 'he'." / «Пиши „он“» among the answers | pronouns, and the gender of every Russian line after it |
| 3 | species | "What are you?" / «Кто ты?» He looks up here, once, and nowhere else. | 5 lines (human, halfling, dwarf, elf, orc) and "Someone rarer" / «Кто-то пореже», which unfolds the other 8 (§4.7) | species |
| 4 | trade | "What's your trade?" / «Чем зарабатываешь?» | 4 lines, one per class (below) | the trade's template (§4.9) |
| 5 | origin | "And before you came here?" / «А до того, как попал(а) сюда?» | 12 origins (§4.8), or own words | background, the body of `character.md`, where the prologue finds the hero |
| 6 | one thing about the hero | "Now tell me one thing about yourself. What you're good at, what you get by on, what you're remembered for." / «Теперь скажи о себе одну вещь. Чем ты хорош(а), чем берёшь, за что тебя помнят». | three written lines, or own words | the entry (§4.6) |
| 7 | the description | "The description I write myself. I've seen you." / «Приметы пишу сам. Я тебя видел». He writes three lines, reads them out and asks "That you?" / «Похоже?» | "That's me." / «Похоже». · "No. Write: …" / «Нет. Пиши: …» · "Look again." / «Посмотри ещё раз». | the entry |

Then he turns the book round and holds out the pen: "Sign." / «Подпиши». The screen offers "Sign." and "Read it to me first." (§4.3).

**The answers are his, written for this hero** (Stas, 2026-12-18, decision 0147: «мы можем динамически их генерировать на основе предыдущих ответов?», then "Model writes every answer" on the card). The column "The screen offers" above is the written pool: what the screen shows when his turn fails, and what a test with no model plays. In a visit on the model, the turn in which he asks a field also writes its answers, from what the book holds so far and what the hero has said:
- **Three answers** to each question (four for the trade, and for the pronoun as many as the run's language has), each a different direction, in the player's voice ("I", never a rule word), one sentence each, by his voice's hard rules (§4.2) and in the hero's grammatical gender once it is known. Own words stay open under them, everywhere they are today.
- **Each answer carries what the book writes.** Name: the name itself. Pronoun: one answer for each pronoun the run's language offers, worded for this hero: he, she and they in English, he and she in Russian, where a `they` answer is dropped like any id off the list. Species: a species id from §4.7, three of them, and "Someone rarer" / «Кто-то пореже» still unfolds the written list, so all thirteen stay reachable. Trade: four answers, one per trade, so no trade is ever out of reach. Origin: one of the twelve origins of §4.8 as its anchor (the background and where the prologue finds the hero come from it), the words his. One thing: three claims, at least one against the hero. The table drops an answer whose id is not on the list, and falls back to the written pool for that question when fewer than its count are left.
- **His line on it is the model's**, as for own words: the three kinds and the five principles (§4.3). The written lines of §4.4 answer the written pool only.
- **One call, not two.** The answers ride on the turn that picks the next question, so a visit makes no more calls than today. The page says he is writing while it runs. His `choose` tool gains `answers` beside `move`: a list of `{id, text}`, required when the move asks a field and refused on any other move. `id` is what the book writes (a pronoun, a species id, a trade, an origin; a kind, favour, neutral or against, at the one thing; none at the name, where an answer is `{text}` alone and `text` is the name itself, held to what his `name` tool holds a name to: one line, at most 60 characters, not empty). `text` is one line of at most 160 characters. The tool refuses a malformed list once, as it refuses any bad argument, so he may write it again within the same turn; after that the table drops an answer with an id off the field's list or a repeated id, and the written pool stands in when too few are left. Nothing calls the model a second time for answers.
- **The same suggestions as in a scene** (Stas, 2026-12-18 22:31Z: «мы можем переиспользовать чуть больше тот же компонент с suggestions что и для сцен»). His answers reach the phone as the seat's `suggest` message, the one a scene's "what to say or do" rows use: `loading` while he writes, then the rows. The page shows them in the scene's dock, rows over the own-words field. A tapped row is sent as the player's text with the row's number (`suggestion.n`), and the table reads the id it kept for that row; a row edited before sending is own words. So the book needs no list of its own on the screen. The seat's types stay as they are, and what the book's ask carries changes, which is a contract change under Rule 1: `contract/protocol.md` says that a book ask's answers come as `suggest` rows, the arrivals fixture and the app's goldens are recorded again, and `contract/CHANGELOG.md` gets its line. The rows are written to the run's tape and sent again after `resume` as a scene's are (what stands, after the open ask), and a replayed tape plays them. The book ask's `options` keep what is not an answer to the question: "Someone rarer", the strike at the reading, "Sign.". The written pool, when a turn falls back, comes the same way.
- **A tapped answer is kept whole.** The visit keeps what was offered for the open question, row by row: the id, the words and, at the one thing, the kind. A row sent as it stands is written as that: the id goes where a written answer's id goes today (the build reads it), and the words go where own words go, into the field on the page, the hero's own account and the reading. A name's row is written as the name, with no turn to take the name out of it. His line on it comes from his `say` turn, told the id and the kind, as for own words; the written lines and objections of §4.4 are never looked up for it. The strike reads the kept kind. Nothing is read back from the model after the tap, and a replayed tape plays the rows and the page as they were recorded.
- **What stays as it was:** the seven fields and "Sign." only when they are filled; his leave; the description (he already writes it); the reading and the strike; the build after the book closes (§4.9), which reads the ids, not the words.

**The clerk's leave** (Stas, 22:33Z: «дай пожалуйста Клерку больше свободы»; «Но форма должна быть заполнена»):
- **He may joke on any answer.** His "Yes, but" (§4.3) may land on what the hero is, on the trade and on the past as well as on the name, the one thing and the mark, whenever he has a line worth the ink. He need not have one every time.
- **He hardly ever guesses** (Stas, 22:43Z: «угадывание убираем или делаем минимальным как прям очевидно и можно из этого сделать шутку»). He fills in an answer himself only when it is plain from what was said and he can make a joke of it, and the screen always offers the way to correct him. He never guesses the hero's past, and he never tells the hero who they are.
- **He may change the order**, join two questions, or skip one he has already filled.
- **He may ask a question or two of his own** (Stas, 23:08Z: «может даже задать пару уточняющих вопросов»). The hero's build is his to choose (§4.9), and when the entry does not tell him which way a pick should go, he asks: at most twice in a visit, before he writes the description, about the hero's life and never about a rule. The screen offers answers and own words, as everywhere, and every offered answer is one the rules can honour. These are not fields of the form, and a visit where he asks neither is whole. Two first drafts, on what core has today:

  | To | He asks (EN / RU) | The screen offers (EN / RU) | It settles |
  | --- | --- | --- | --- |
  | the Wizard | "When it goes badly, what do your words do first: burn, shield you, or get you out?" / «Когда дело плохо, что твои слова делают сперва: жгут, берегут тебя или уносят тебя оттуда?» | "Burn." · "Shield me." · "Get me out." / «Жгут.» · «Берегут меня.» · «Уносят меня оттуда.» | which spells are in the book and ready |
  | the Fighter | "What's in your hands when the fighting starts?" / «Что у тебя в руках, когда начинается драка?» | "One long blade, in both hands." · "A blade and a shield." · "A bow, from as far off as I can get." / «Один длинный клинок, в обеих руках.» · «Клинок и щит.» · «Лук, и чем дальше, тем лучше.» | the fighting style and the arms carried |

  The Cleric and the Barbarian leave him almost nothing to choose in today's core (one Divine Order, five first spells of which four are ready, one set of arms), so he asks them nothing yet.
- **The form must be filled.** The table checks the seven fields, not the road: he cannot say "Sign." while one is empty, and every field is the player's own answer or, in the rare case above, his line that the player let stand.

Rules of the page:
- **A question says what he wants.** When he asks, he may take up to three sentences, so that a first-timer knows what kind of answer is wanted. The question at 6 is about the hero's past ("what you're remembered for" / «за что тебя помнят»), not a wish.
- **No empty box.** Every question has written answers on the screen and room for own words.
- **He explains no rule of the game.** Objecting, correcting him, asking for the reading and striking a line are only ever answers the screen offers. He never announces them, and he never speaks of the offered answers.
- **What cannot be seen, only the hero knows**: the name, the past, the one thing. **What can be seen, he writes himself**, having looked up once, and asks whether it is like.

The four trades:
- "I stand in front and hold the line." / «Я встаю впереди и держу удар.» → Fighter
- "I keep the others alive, and keep faith." / «Я не даю своим умереть и держусь веры.» → Cleric
- "I know words that bend the world a little." / «Я знаю слова, которые чуть-чуть гнут мир.» → Wizard
- "When the fight starts, nobody holds me back." / «Когда начинается драка, меня не удержать.» → Barbarian

### 4.2 The clerk

**The card.** Stas brought this from a session of his own with another model ("Astra") at 21:30Z and asked at 22:44Z that it stay. It is kept word for word; §4.2 and §4.3 are built on it.

> «Мелкий шрифт» · Писарь
>
> Писарь выигрывает предложение, игрок выигрывает историю.
>
> **Пять принципов**
> 1. Буквальная щедрость. Писарь действительно даёт игроку то, что он просит. Иногда даже больше.
> 2. Скрытая цена. Проблема не в полученном, а в том, что шло с ним в комплекте.
> 3. Двусмысленная реальность. Непонятно, обладает ли писарь сверхъестественными способностями или просто исключительно хорошо разбирается в людях.
> 4. Необратимость. Сказанное становится частью биографии. Возражения лишь обогащают её.
> 5. Комедийная справедливость. Игрок должен подумать: «Вот же сволочь. А ведь формально прав».
>
> **Голос и тайна**
>
> Ориентир — Ананси. Писарь помогает тебе получить в точности ту жизнь, о которой ты попросил. В его распоряжении книга прибытий, казённые чернила и знание портовых нравов. Он умён, устал и немного тщеславен насчёт почерка. Ему хватает одной-двух фраз.
>
> Природа писаря остаётся открытой до конца игры. Рассказчик может показать влажные чернила, быстрый взгляд писаря, собаку у порога. Что из этого было причиной, игрок решает сам. Даже в финале у этой сцены нет авторской разгадки.
>
> **Последнее слово игрока**
>
> Возражая, игрок добавляет в биографию новую подробность. При чтении записи вслух у него остаётся обещанное право вычеркнуть одну строку до закрытия книги.

**Who he is.** He keeps the arrivals book and writes down everyone the lighters carry up the firth. He keeps his word to the letter, never lies, never says no, and gives each stranger exactly what they said, a little more literally than they meant it. He is clever, tired, and a little vain about his hand; what he has is the arrivals book, the harbour's ink and a knowledge of how the port lives. He takes no coin. He wants a line worth the ink, and what he really collects is the ending, which he asks every stranger to come back and tell him.

- **His reference is Anansi**, in this design and in his prompt: "He helps you get exactly the life you asked for." The older project rule "never Anansi" in the Narrator's voices was lifted on 2026-12-15: Fireside names him as its prototype (`bible/reference-narration.md`). He has no name in the world, and nobody there calls him Anansi, a trickster or a devil. Asked, he says "Clerk. It's done for the book so far." / «Писарь. Книге пока хватало».
- **Long spidery fingers in fingerless black gloves** / «длинные паучьи пальцы в чёрных перчатках» (Stas, 22:45Z: «его длинные паучьи пальцы в перчатках»). The gloves are his one anachronism (the project's rule: exactly one worn everyday item from the 1970s to 90s per character). The fingers are as far as the spider goes: no spider, web or thread appears on him or near him as a thing, because the web is the Arachas cult's sign, and his prompt says so next to the name.
- **He knows all of Wend**, not only the port: his second sentence is the advice of a man who knows the whole valley.
- **He may add to the map and the lore.** He, and only he, may put new things into the world without a read against the lore first: a convent, a chapel with a blind man, a first Tom with tabs in three taverns. What he writes is so. «Это буквально его job description». The rule that nothing is added to creatures or scenes without Stas's yes stands for everyone else. For a written line, what it adds is added once, as content, with the line; for a player's own words, what the model's clerk adds lives in that hero's entry, which the Narrator reads, so it is true at that table.
- **It is never settled what he is.** Whether he has any power or simply knows people very well stays open to the end of the game. The Narrator may show wet ink, a quick glance, a dog at the door; which was the cause is the player's to decide. The Narrator shows and never confirms.
- **"The other column" / «другая графа».** The book has a column for how each stranger left, and he asks every one of them to come back and fill it. Never answered: how old the book is, whether the tower ever had another clerk, what he does with the endings. He can be met again only at the book, in the same chair. No pack goes to Cork Island today, so this is a line on the board, owed with the first Saltmouth quest after the Mill.

**His voice, as rules a model can follow:**
1. Three words of a pen, and they are fixed. To anything the hero says of themself: "Just as you say." / «Так и запишем». To an objection: "Noted." / «Записано». To the strike: "Struck." / «Вычеркнул». Never "no", never "you mean", never "wrong", never "Granted".
2. He answers in his pen word and at most two short sentences; he may write between them ("He writes.", "He writes for some time."). Asking, he may take three.
3. Exactness is the joke. He grants the words, not the wish, and what he adds is a plain consequence taken literally, never a fault the player did not claim ("I said 'strong', and he heard 'stupid'" is the failure). The consequence may be to the hero's good (§4.3, three kinds of answer).
4. He never raises his voice and never takes anything back.
5. He is vain about his hand. He reads his own best line slower, which is why he cannot refuse to read aloud.
6. One dry detail a turn, no comparisons. He does not speak or feel for the hero.
7. Words he never uses: a number, a rules word, a god, a creature's kind, "soul", "devil", "deal", "bargain", "contract", "fine print", "small print". The title says "fine print"; he never does.
8. Openings vary: not every answer begins with the pen word and "He writes." In one visit "Just as you say." is heard twice or three times, not on every answer (Vera: "by the third time I could hear the machinery").

**Written lines** (the model fills nothing in here):

| Moment | EN | RU |
| --- | --- | --- |
| The opening | "I ask, you answer." | «Я спрашиваю, ты отвечаешь» |
| Asked his name | "Clerk. It's done for the book so far." | «Писарь. Книге пока хватало» |
| A plain complaint that it isn't fair | "Noted. Fair is another book; this one is accurate." | «Записано. Справедливость в другой книге. Эта точная» |
| Asked to read | "Aloud, then. It's better aloud." | «Вслух так вслух. Вслух оно даже лучше» |
| After the one strike | "Don't ask for a second. The ink's not mine to waste." | «Вторую не проси. Чернила казённые» |
| As the hero leaves | "Come back and tell me how it ends. I've left the column open." | «Вернёшься — расскажешь, чем кончилось. Графу в книге я оставил пустой» |

**What he never does.** Says no or corrects. Lies. Explains a rule, himself, his age or the book's age. Mentions the strike before he has read. Looks up, except at "What are you?". Leaves the tower. Takes coin. Is warm in manner or soft-faced (that is Ansel's tell in «Камень A»). Says the theme. Has the Narrator confirm anything uncanny about him.

### 4.3 The game: "Yes, but"

> The clerk wins the sentence; the player wins the story. / «Писарь выигрывает предложение, игрок выигрывает историю».

Five principles, which every line is written and judged by:
1. **Literal generosity.** He really gives what was said. Sometimes more.
2. **The hidden price.** The trouble is never the thing received; it is what came bundled with it. The scent is real. The cats came with it. When the hero speaks against themself, what came bundled is to their good (below).
3. **An ambiguous reality.** §4.2: never settled, never confirmed.
4. **No taking back.** What is said becomes biography. An objection only enriches it.
5. **Comic justice.** The player should think: "What a swine. And formally he's right." / «Вот же сволочь. А ведь формально прав». This is the test of every line, and the question Vera is asked about each.

How it plays:
- **The answer.** The clerk writes the hero's words down exactly and adds one observation of his own: the "but". Which way it cuts, and whether there is one at all, goes by the three kinds below. The name and the one thing nearly always get one; what the hero is, the trade, the past and a detail dictated at "No. Write: …" get one when he has a line (§4.1). A written answer gets its written line (§4.4). Own words get a line from the model's clerk, by the five principles and his voice rules.
- **Three kinds of answer** (Stas, 22:52Z: «Давай позволим ему быть благосклонным к Вере/Игроку и давай не только плохие черты»).
  1. **In the hero's favour** ("I'm strong", "I sing so that people cry"). He grants it, and adds the trouble that came bundled with it. This is the "but" of the five principles.
  2. **Neither for nor against** (a mole, the colour of the hair, the left hand). He writes it down with "Noted." and adds nothing: «Если что-то нейтральное типа родинки то такие штуки не требуют НО». Correcting him is never answered with a trouble just for having spoken.
  3. **Against the hero** ("I'm a coward", "I lie"). He grants that too, and what came bundled with it is to the hero's good: «если пользователь говорит что-то плохое про себя то можно добить НО которое дает тебе плюсы в карму». The same literalness, turned the other way: "Cowards here live to see grandchildren."

  He is allowed to be on the hero's side, and now and then he is: a line of his may end in the hero's favour even where they claimed nothing bad (the village of §4.5). His manner does not change with it. A kindness is said as flatly as a trouble, it is never praise or comfort, and the test of principle 5 holds for it: formally he is right.
- **What a "but" is about:** how the hero looks, smells, sounds, and how the book has them down. It is never a number and never a rule.
- **Objecting.** After every "but" the screen offers one written objection, own words, and saying nothing. An objection takes nothing back. It adds a detail to the hero's own account, in the player's words ("Noted: a mole, left cheek."), and he answers it by the same three kinds: another trouble if the detail is a claim, a kindness if it is a confession, a bare "Noted." if it is neither.
- **The reading.** At "Sign." the screen offers "Sign." and "Read it to me first." Asked, he reads the entry aloud in two parts: "By her own account" / «С её слов», which is everything the player said, objections included; and "The clerk's observations" / «Наблюдения писаря», which is every "but". This is the first time the word "observations" is heard.
- **The strike.** After the reading the screen offers each of his observations to strike, and "Sign as it stands." One may be struck, any one. He says "Struck." and what is left without it. Only his observation goes; the hero's own words under it stand. The limit is said only after it is used. Whoever signs unread keeps every line.
- **Nothing is counted in the visit.** There is no price table, no ladder for arguing, no deed for objecting, reading or signing unread, and no margin note a scene must read. The hero's numbers are chosen once, after the book closes, from the whole entry (§4.9).
- **What the lines leave.** Each kept observation is a standing mark in the hero's entry (cats follow; the watch looks twice; nobody asks the liar to stand surety), which the Narrator plays wherever it fits, for the hero or against, as it was written. It is not a bespoke scene.

### 4.4 The thirteen lines

Russian lines take the hero's gender from question 2; where a form differs, both are written. "Asked at" names the field of §4.1: 1 the name, 6 the one thing, 7 a mark the player dictates at "No. Write: …".

| # | Asked at | The player says | The clerk (EN) | Игрок | Писарь (RU) | The mark it leaves |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 6 | Nobody notices me. | "Just as you say." The pen stops. "Remind me. Who?" | Меня никто не замечает. | «Так и запишем». Перо останавливается. «Напомни. Кого?» | people forget the hero: an order, a name, to wake them |
| 2 | 6 | I sing so that people cry. | "Just as you say: they cry." He writes. "At the drinking songs too. You won't be asked to weddings. You'll always be asked to funerals." | Пою так, что плачут. | «Так и запишем: плачут». Пишет. «От застольных тоже. На свадьбы тебя звать не будут. На похороны будут всегда». | every song brings tears |
| 3 | 7 | No distinguishing marks. | "Just as you say: none." He writes. "That's the description of the three they're looking for up the whole valley." | Особых примет нет. | «Так и запишем: нет». Пишет. «По таким приметам по всей долине ищут троих». | the watch looks twice |
| 4 | 7 | I smell of expensive scent. | "Just as you say. Real scent, from over the sea. Whale oil." He writes. "The cats here know quality." | От меня пахнет дорогими духами. | «Так и запишем. Духи настоящие, заморские. На ворвани». Пишет. «Кошки тут разбираются». | cats follow |
| 5 | 6 | I don't talk much. | "Just as you say. In these parts silence gives consent." He writes for some time. "While I was writing you stood surety for a stranger, and took a goat till Thursday." | Я мало говорю. | «Так и запишем. В наших краях молчание — знак согласия». Пишет довольно долго. «Пока я писал, ты поручился / поручилась за незнакомца и взял / взяла козла до четверга». | silence is taken as yes |
| 6 | 6 | I've got money. | "Just as you say. The book lies open; that's the rule." He turns a page. "The pickpockets here can read." | Я при деньгах. | «Так и запишем. Книга лежит открытой, порядок такой». Переворачивает страницу. «Карманники тут грамотные». | the purse is known |
| 7 | 1 | (the name, here Tom) | "Good name. It owes money in three taverns already." He writes. "Tom the Second. The debts are the first Tom's." | (имя, здесь Том) | «Хорошее имя. На него в трёх трактирах уже записан долг». Пишет. «Том Второй. Долги остались от первого». | taken for the namesake |
| 8 | 6 | I can tell any coin by its ring. | "Just as you say. So can the blind man by the chapel. Bear it in mind when you tell people what you gave." | Любую монету узнаю по звону. | «Так и запишем. Слепой у часовни тоже узнаёт. Помни об этом, когда станешь рассказывать о своей щедрости». | someone always knows what was really given |
| 9 | 7 | My low notes make the windows rattle. | "Just as you say. Get paid before the serenade. Especially if the glazier's paying." | Беру такую низкую ноту, что стёкла дрожат. | «Так и запишем. Под окнами пой только за плату вперёд. Особенно если платит стекольщик». | glass does not last near the hero |
| 10 | 6 | Nobody ever hears me come into a room. | "Just as you say. My grandfather walked like that. Took to wearing his keys on his belt." | Хожу так тихо, что никто не слышит, как я вхожу. | «Так и запишем. Мой дед так ходил. Потом стал носить ключи на поясе». | the hero hears what was not meant for them |
| 11 | 6 | I haven't an enemy left alive. | "Just as you say. I'll leave room for the widows. You haven't met them yet." | У меня не осталось ни одного живого врага. | «Так и запишем. Для вдов оставлю место. Знакомство с ними у тебя впереди». | widows |
| 12 | 6 | I hold the door until the last lady's through. | "Just as you say. On Sundays, take the long way round the convent." | Дверь я держу, пока не пройдёт последняя дама. | «Так и запишем. Женский монастырь по воскресеньям обходи огородами». | the hero cannot leave a door |
| 13 | 7 | I smell of freshly turned earth. | "Just as you say. If you get stuck in a cellar, call up and give your name. Don't start by scratching at the lid." | От меня пахнет свежевскопанной землёй. | «Так и запишем. Если застрянешь в погребе, сперва назовись. Скрестись в крышку не советую». | taken for the risen dead |

Each line owes one written objection and the clerk's answer to it, for the screen to offer after the "but". One exists: "I've never even met the first Tom." / "Noted: never met him. He says the same of you." («Я с первым Томом даже не знаком(а).» / «Записано: не знаком(а). Он про тебя говорит то же самое»).

**His lines on what the hero is, the trade and the past** (first drafts by the thread after 22:33Z; three were read by Vera inside the visit; one line is owed for each of the thirteen species, the four trades and the twelve origins):

| On | The clerk (EN) | Писарь (RU) |
| --- | --- | --- |
| a halfling | "A halfling. The harbour due is not halved." | «Полурослик. Пошлину беру как с целого / целой». |
| an elf | "An elf. The column for age is narrow. I'll put: long ago." | «Эльф. Графа „возраст“ у меня узкая. Пишу: давно». |
| a dragonborn | "Dragonborn. Just as you say. Don't breathe on the book." | «Драконорождённый. Так и запишем. На книгу не дыши». |
| a goblin | "A goblin. Purses in town get counted twice now: before you, and after." | «Гоблин. Кошельки в городе теперь считают дважды: до тебя и после». |
| a hobgoblin | "A hobgoblin. March in step, do you? There's no rank here. There's a queue." | «Хобгоблин. В ногу ходишь? Строя тут нет. Есть очередь». |
| a satyr | "A satyr. Under 'from' I'll put: behind the door. Which door I don't ask; each of you names another." | «Сатир. В графе „откуда“ пишу: из-за двери. Какой двери, не спрашиваю: вы все называете разную». |
| the Fighter's line | "In front, just as you say. Those behind asked me to thank you. In advance." | «Так и запишем: впереди. Те, кто сзади, просили передать спасибо. Заранее». |
| the Cleric's line | "Just as you say. They'll wake you at night. Always at night." | «Так и запишем. Будить тебя будут ночью. Всегда ночью». |
| the Wizard's line | "A little. Just as you say. In your trade the eyebrows go first, and you have both. I'll put: new to it." | «Чуть-чуть. Так и запишем. В твоём ремесле первыми уходят брови, а у тебя обе на месте. Пишу: начинающий / начинающая». |
| the Barbarian's line | "Nobody holds you back, just as you say. So fights will be started by whoever needs you to come." | «Так и запишем: не удержать. Значит, драку начнёт тот, кому надо, чтобы ты пришёл / пришла». |
| origin 12, the village reader | "A village remembers the voice that read it the bad news. The good news it gets from the smith now. He spits before every comma." | «Деревня помнит голос, которым ей читали плохие новости. Хорошие ей теперь читает кузнец. Перед каждой запятой он сплёвывает». |
| origin 5, the debt | "Just as you say: the debt stayed behind. Debts walk slower than people. They don't stop for the night." | «Так и запишем: долг остался позади. Долги ходят медленнее людей. Зато не останавливаются на ночь». |

**His lines when the hero speaks against themself** (the third kind of §4.3; first drafts by the thread after 22:52Z, read by nobody yet; samples for the model's clerk and candidates for the written list, none of them among the thirteen):

| The hero says (EN) | The clerk (EN) | Герой (RU) | Писарь (RU) | Mark |
| --- | --- | --- | --- | --- |
| I'm a coward. | "Just as you say. Cowards here live to see grandchildren. The brave get a good stone." | Я трус / трусиха. | «Так и запишем. Трусы тут доживают до внуков. Храбрым ставят хороший камень». | the careful are glad to have the hero along |
| I lie. | "Just as you say. Nobody here calls a liar as witness, or asks one to stand surety. You'll sleep better than most of the street." | Я вру. | «Так и запишем. Лжеца тут не зовут в свидетели и не просят поручиться. Спать будешь лучше всей улицы». | nobody ties the hero to another's trouble |
| I'm unlucky. | "Just as you say. They'll be glad of you at the dice. You'll be fed and stood a drink before you sit down." | Мне не везёт. | «Так и запишем. За кости тебя посадят охотно. Накормят и нальют ещё до игры». | gamblers treat the hero |
| I'm plain to look at. | "Just as you say. People tell a plain face the truth. A handsome one gets told what it likes." | Я некрасивый / некрасивая. | «Так и запишем. Некрасивым тут говорят правду. Красивым говорят приятное». | people are straight with the hero |
| I owe everybody. | "Just as you say. Whoever you owe wants you alive. You'll be the best-guarded stranger in the port." | Я всем должен / должна. | «Так и запишем. Кому ты должен / должна, тому ты нужен живым / нужна живой. Охранять тебя будут лучше всех в порту». | creditors look after the hero |

Struck from the list by Stas: the bald one-eyed blonde, the share in the ship, the scar and the goose (and the swan with it).

### 4.5 One whole visit

A sample of the whole form, with the clerk using his leave: he writes "she" from the name, jokes about the halfling, the trade and the past, asks one question of his own (about her words, which settles her spells), and writes the description himself. The lines in brackets are the answers the screen offers. The species and origin lines are shown here in the hero's first person; §4.7 and §4.8 still hold them in the second, and the third pass turns them. Two of the three kinds of answer (§4.3) are in it. The trade and "I don't talk much" are in the hero's favour and get a "but". The mole is the player's own words and neither for nor against her, so he writes it down and adds nothing. The village line shows him well-disposed: what it says of the smith is on her side.

> He does not look up. Long spidery fingers in black gloves with the tips cut off, and a pen. "I ask, you answer."
>
> "We'll start with the name. It's what you'll be called."
>
> — Ann.
>
> "Good name. It owes money in three taverns already." He writes. "Ann the Second. The debts are the first Ann's. I'll put 'she', same as the first."
>
> (offered: I've never even met the first Ann. · Put "he". · own words · say nothing)
>
> — I've never even met the first Ann.
>
> "Noted: never met her. She says the same of you."
>
> Now he looks up. Once. "What are you?"
>
> (offered: Like most people anywhere. · Small, light on my feet, and luck tends to like me. · Short, broad, and hard to put down. · I live long, sleep lightly and see in the dark. · Big, and I get back up when others stay down. · Someone rarer)
>
> — Small, light on my feet, and luck tends to like me.
>
> "A halfling. The harbour due is not halved." He looks down at the book again.
>
> "What's your trade?"
>
> (offered: I stand in front and hold the line. · I keep the others alive, and keep faith. · I know words that bend the world a little. · When the fight starts, nobody holds me back.)
>
> — I know words that bend the world a little.
>
> "A little. Just as you say. In your trade the eyebrows go first, and you have both. I'll put: new to it."
>
> "And before you came here?"
>
> (offered: I read every paper aloud for a village that couldn't, until I read one it didn't like. · I copied maps for a council of mages, and once drew a border I had never seen. · I kept the harbourmaster's books, and know what every ship really carried. · others · own words)
>
> — I read every paper aloud for a village that couldn't, until I read one it didn't like.
>
> "A village remembers the voice that read it the bad news. The good news it gets from the smith now. He spits before every comma."
>
> "When it goes badly, what do your words do first: burn, shield you, or get you out?"
>
> (offered: Burn. · Shield me. · Get me out. · own words)
>
> — Burn.
>
> "Burn. Then I'll leave a line for the eyebrows."
>
> "Now tell me one thing about yourself. What you're good at, what you get by on, what you're remembered for."
>
> (offered: I don't talk much. · I sing so that people cry. · Nobody notices me. · own words)
>
> — I don't talk much.
>
> "Just as you say. In these parts silence gives consent." He writes for some time. "While I was writing you stood surety for a stranger, and took a goat till Thursday."
>
> "The description I write myself. I've seen you." He writes three lines and reads them out. "Halfling. Slight, dry, hair under a kerchief, one ear out. Ink on the fingers, both hands, and on the end of the nose. Carries: a staff, a book, two knives." The pen stops. "That you?"
>
> (offered: That's me. · No. Write: … · Look again.)
>
> — No. Write: I have a mole on my left cheek.
>
> "Noted: a mole, left cheek." He adds it. "Now it's you."
>
> He turns the book round to you and holds out the pen. "Sign."
>
> (offered: Sign. · Read it to me first.)
>
> — Read it to me first.
>
> "Aloud, then. It's better aloud." He turns the book back to himself. One long finger goes down the lines. He reads flatly: "Ann the Second, a halfling. By her own account: knows words that bend the world a little, and they burn first; read papers to a village; talks little; a mole on the left cheek. The clerk's observations: owes in three taverns; has not met the first Ann; pays the harbour due unhalved; new to her trade, both eyebrows present; a village has its good news from the smith now; agrees readily, has stood surety for a stranger and taken a goat till Thursday." He holds out the pen again.
>
> (offered: touch any one of his observations to strike it · Sign as it stands.)
>
> — Strike the stranger and the goat.
>
> "Struck." One neat stroke. "The surety and the goat are off the page. Nobody has told the goat." He caps the inkwell. "Don't ask for a second. The ink's not mine to waste."
>
> You sign. He blots your name without reading it.
>
> "Come back and tell me how it ends. I've left the column open."

In Russian:

> Он не поднимает глаз. Из обрезанных чёрных перчаток торчат длинные паучьи пальцы. В них перо. «Я спрашиваю, ты отвечаешь».
>
> «Начнём с имени. Так тебя и будут звать».
>
> — Анна.
>
> «Хорошее имя. На него в трёх трактирах уже записан долг». Пишет. «Анна Вторая. Долги остались от первой. Пишу „она“, как первую».
>
> (на выбор: Я с первой Анной даже не знакома. · Пиши «он». · своими словами · промолчать)
>
> — Я с первой Анной даже не знакома.
>
> «Записано: не знакома. Она про тебя говорит то же самое».
>
> Тут он поднимает глаза. Один раз. «Кто ты?»
>
> (на выбор: Как большинство людей где угодно. · Маленькая, быстрая, и удача меня любит. · Невысокая, широкая, и с ног меня не сбить. · Живу долго, сплю чутко и вижу в темноте. · Большая, и встаю, когда другие уже лежат. · Кто-то пореже)
>
> — Маленькая, быстрая, и удача меня любит.
>
> «Полурослик. Пошлину беру как с целой». Он снова опускает глаза в книгу.
>
> «Чем зарабатываешь?»
>
> (на выбор: Я встаю впереди и держу удар. · Я не даю своим умереть и держусь веры. · Я знаю слова, которые чуть-чуть гнут мир. · Когда начинается драка, меня не удержать.)
>
> — Я знаю слова, которые чуть-чуть гнут мир.
>
> «Чуть-чуть. Так и запишем. В твоём ремесле первыми уходят брови, а у тебя обе на месте. Пишу: начинающая».
>
> «А до того, как попала сюда?»
>
> (на выбор: Читала бумаги вслух деревне, которая не умела, пока не прочла ту, что ей не понравилась. · Переписывала карты для совета магов и однажды нарисовала границу, которой не видела. · Вела книги начальника порта и знаю, что на самом деле вёз каждый корабль. · другое · своими словами)
>
> — Читала бумаги вслух деревне, которая не умела, пока не прочла ту, что ей не понравилась.
>
> «Деревня помнит голос, которым ей читали плохие новости. Хорошие ей теперь читает кузнец. Перед каждой запятой он сплёвывает».
>
> «Когда дело плохо, что твои слова делают сперва: жгут, берегут тебя или уносят тебя оттуда?»
>
> (на выбор: Жгут. · Берегут меня. · Уносят меня оттуда. · своими словами)
>
> — Жгут.
>
> «Жгут. Значит, для бровей оставлю строчку».
>
> «Теперь скажи о себе одну вещь. Чем ты хороша, чем берёшь, за что тебя помнят».
>
> (на выбор: Я мало говорю. · Пою так, что плачут. · Меня никто не замечает. · своими словами)
>
> — Я мало говорю.
>
> «Так и запишем. В наших краях молчание — знак согласия». Пишет довольно долго. «Пока я писал, ты поручилась за незнакомца и взяла козла до четверга».
>
> «Приметы пишу сам. Я тебя видел». Пишет три строки и читает: «Полурослик. Мелкая, сухая, волосы под платком, одно ухо наружу. Руки в чернилах, обе, и кончик носа тоже. При себе: посох, книга, два ножа». Перо останавливается. «Похоже?»
>
> (на выбор: Похоже. · Нет. Пиши: … · Посмотри ещё раз.)
>
> — Нет. Пиши: у меня родинка на левой щеке.
>
> «Записано: родинка, левая щека». Дописывает. «Теперь похоже».
>
> Он поворачивает книгу к тебе и протягивает перо. «Подпиши».
>
> (на выбор: Подписать. · Сначала прочти вслух.)
>
> — Сначала прочти вслух.
>
> «Вслух так вслух. Вслух оно даже лучше». Он разворачивает книгу обратно к себе. Длинный палец идёт по строчкам. Читает он ровно: «Анна Вторая, полурослик. С её слов: знает слова, которые чуть-чуть гнут мир, и первым делом они жгут; читала бумаги деревне; говорит мало; родинка на левой щеке. Наблюдения писаря: должна в трёх трактирах; с первой Анной не знакома; пошлину платит как целая; в ремесле начинающая, брови на месте, обе; хорошие новости деревне теперь читает кузнец; соглашается легко, поручилась за незнакомца, взяла козла до четверга». Он снова протягивает перо.
>
> (на выбор: тронь любую строку его наблюдений, чтобы вычеркнуть · Подписать как есть.)
>
> — Вычеркнуть незнакомца и козла.
>
> «Вычеркнул». Ровная черта. «Поручительства и козла на странице больше нет. Козлу пока не сказали». Закрывает чернильницу. «Вторую не проси. Чернила казённые».
>
> Ты подписываешь. Он промокает твоё имя, не читая.
>
> «Вернёшься — расскажешь, чем кончилось. Графу в книге я оставил пустой».

### 4.6 The entry, and the face

**The description** is the form's seventh field, and the player never faces an empty box. The clerk writes three lines and reads them out:

> "Halfling. Slight, dry, hair under a kerchief, one ear out." / «Полурослик. Мелкая, сухая, волосы под платком, одно ухо наружу».
> "Ink on the fingers, both hands, and on the end of the nose." / «Руки в чернилах, обе, и кончик носа тоже».
> "Carries: a staff, a book, two knives." / «При себе: посох, книга, два ножа».
> "That you?" / «Похоже?»

- Line 1 is the body and face, from the species and he / she. Line 2 is the mark the past left. Line 3 is what the hero carries, taken by code from the arms he chose for the hero (§4.9) and never invented, so no line contradicts the inventory (acceptance 3). The model writes lines 1 and 2.
- "No. Write: …" opens lines 1 and 2 for the player's own words. The species word and all of line 3 are written by code, so own words cannot turn a goblin into a human or put a sword in an empty hand. What the player dictates here is the hero's own account, and he takes it by the three kinds of §4.3: a mole is written down and nothing is added; the four marks of §4.4 are offered there, and they are claims with their own lines.
- "Look again": he does not look. He strikes the lines out and writes three others.
- Two limits on the model: the mark is never a wound somebody gave the hero (the hot origins stay the player's to tell), and no line names a creature's kind (bible rule A2).

**The entry** is what the book holds when it closes, and it is stored with the hero as `look` (0116's `character.md` header): the name as he wrote it and the species word; the three lines of the description as the player left them; the hero's own account (the one thing, and every detail the player dictated or added by objecting); and the clerk's observations that were not struck. It is shown on the sheet and the people page, read by the Narrator and by the companions at first meeting, and it is what the face is drawn from.

**The face.** Behind the clerk a boy sits on a salt sack with a board on his knees and a stick of charcoal; he has been looking at the hero the whole time. "Hold still for him. A description fits ten men. A face fits one. His sheet goes into the town on the same boat as you." / «Не вертись. Под приметы подойдут десятеро. А лицо одно. Его лист уйдёт в город на той же лодке, что и ты».
- On the hero's page, where the face will be, stands **the hero's doodle** (Stas, 2026-12-18: «нам надо сгенерировать дудлы на каждое сочетание расса + класс»; decision 0150): a small pencil figure of the hero, whole, in the hand of the map's margin doodles, as the boy's first quick sketch on the corner of his board.
  - It is one of 104 figures drawn beforehand, one for each people (13), trade (4) and he / she, and never drawn at the table. The table picks it from what the book holds. It appears once the species, the trade and the pronoun are all written, and it is replaced when one of them is corrected. Until then the page shows no figure and no outline.
  - A hero spoken of as "they" has no figures of their own: the table takes one of the two for that people and trade by the hero's name, the same one every time, and says nothing about it.
  - It is a doodle and not a likeness. It is at least funny (art skill §7), serious about itself, never sad; it shows the people and the trade and nothing of the entry, so no own words change it. The face chosen at the quay gate, below, is the hero's face on the sheet, on the people page and in the story. The doodle stays in the book, at the head of the hero's page.
  - The figures are writers' content: `portraits/heroes/<light|dark>/<people>-<he|she>-<trade>.webp` in nat20-studio, on a transparent ground, cut from one sheet of four per hero so that the four trades of one people are one person. Each is baked twice, in the light page's pencil and in the dark page's, as the chapter drawings are, so the phone tints nothing; on the dark page a filled shape would glow, so the kobolds' dark lenses keep their fill there and only rim and glint are drawn. How they were drawn, every round and every prompt, is `references/hero-doodles/` there. A new people or trade owes its figures in the same PR that adds it to the book's lists.
  - The page learns of it as art: the book's page carries the figure's two art paths, light and dark (`doodle`, absent while there is none; an additive field under Rule 2), and the seat fetches the one for its theme by the art route like a chapter drawing, once the page has named it. No species or trade id is added to the wire for it. A hero spoken of as "they" has a figure once the name is written.
- At the prologue's second stop a watchman at the quay gate unrolls two sheets and holds them up to the hero's face: "The boy always does two. Which is you?" / «Мальчишка всегда рисует по два. Который ты?» The player touches one, and that is the hero's face for the whole game. "Near enough." / «Сойдёт». He rolls up the other and keeps it.
- The two drawings differ on purpose, one harder and one kinder.
- The gate is a gate between the old quay and the town (new lore, one clause), not *Fair in Wend*'s fair gate. It is also the gate that shuts on the kobolds' night crews at dusk. A kobold hero comes up at dusk: the watchman checks the face through the wicket, says «Сойдёт», and keeps the gate shut.
- The drawing is made from the species, he / she and the entry, own words included, in the style of the drawn-face set the people of the Wend already have (portraits-drawn-v1). It is saved as the hero's `face.jpg`.
- If the drawing is not ready or was refused, the watchman has no sheets, nothing is said, and the doodle goes on standing where the face would be.
- A town that keeps the sheet the player did not pick is a debt, owed to the first Saltmouth quest after the Mill. For origin 2, whoever of the company stayed in Saltmouth looks at the sheet longer than at the hero.
- **Making the drawing is a task of its own** (decision 0143): Seedream 5.5 on our fal key, drawn by the table server from the entry with our drawn faces as style references. A ChatGPT sign-in can't make images (spike, 2026-12-17). Until it lands, everything above works without it.
- Not now: the player's own photograph redrawn (a real face leaving the device needs its own consent and decision); a later redraw (a painter at the Saltmouth fair is a hook with no row).

### 4.7 Species: the nine of SRD 5.2.1, and four of our own

The book shows five lines (human, halfling, dwarf, elf, orc) and "Someone rarer" / «Кто-то пореже», which unfolds the other eight. No species is second-class in play. Each line is plain words with no rules word.

| Species | The line (EN) | In the Wend | Fork work | Sees in the dark (§5) · inert while Stealth is out |
| --- | --- | --- | --- | --- |
| Human | "Like most people anywhere." | most of the valley | done | no |
| Dragonborn | "Scaled, with a dragon's breath in your chest." | Ilsa | done | Darkvision |
| Halfling | "Small, light on your feet, and luck tends to like you." | the Corrins, the road folk | S: Brave, Luck, Nimbleness | no · Naturally Stealthy inert |
| Dwarf | "Short, broad, and hard to put down." | from over the sea | S to M: Dwarven Toughness, poison resistance, Stonecunning | Darkvision |
| Orc | "Big, and you get back up when others stay down." | from over the sea | S: Adrenaline Rush, Relentless Endurance | Darkvision |
| Goliath | "Head and shoulders above everyone, with a giant somewhere in the family." | from over the sea | S to M: one giant ancestry, Powerful Build | no |
| Elf | "You live long, sleep lightly and see in the dark." | from over the sea | M: lineage spells, Fey Ancestry, Keen Senses, Trance | Darkvision |
| Gnome | "Small, and very hard to fool." | from over the sea | M: Gnomish Cunning, lineage spells | Darkvision |
| Tiefling | "Horned, with something old and not quite human in your blood." | from over the sea | M: legacy spells, resistance | Darkvision |
| **Goblin** (ours) | "Green-skinned, sharp-toothed, and people look at you twice." | the hills; a goblin hero comes by origins 4 to 6 only | S: our overlay species `nat20_demo::species.goblin` | Darkvision · the Hide half of Nimble Escape inert |
| **Kobold** (ours) | "No taller than a child, scaled, squinting at daylight; your people call a dragon kin." | the firth's night crews; the caves under Dancers' Cape | S: overlay; Small, Darkvision, Pack Tactics, Sunlight Sensitivity (SRD Kobold Warrior) | Darkvision · Sunlight Sensitivity bites only once E11 can tell sunlight from other Bright Light |
| **Hobgoblin** (ours) | "Tall kin of the goblins, and you keep step with whoever stands beside you." | from beyond the mountains | S: overlay; Medium, Darkvision, Pack Tactics (SRD Hobgoblin Warrior) | Darkvision |
| **Satyr** (ours) | "Goat-legged and fleet, from a country on no map, and magic rarely takes hold of you." | from Behind the Door | S: overlay; Medium, Speed 40 ft., Magic Resistance (SRD Satyr) | no |

- **The nine** are exactly SRD 5.2.1's "Character Species". The Aasimar is in the 2024 Player's Handbook and not in the SRD, so Rule 7 keeps it out.
- **Four of our own**, each built only from pieces on SRD 5.2.1 stat blocks, in our overlay (Rule 6), in our own words: the goblin (Small, Darkvision, Nimble Escape as the Goblin Warrior has it), the kobold, the hobgoblin, the satyr. Their traits stand as the SRD words them, and nothing holds any of them down. Said plainly: Pack Tactics with no drawback makes the hobgoblin stronger in a fight than any of the nine, and the Mill gets easier for a hobgoblin hero; that is accepted.
- **The test for any later species of our own:** every trait is on an SRD stat block; none needs a rule that is out of scope; the Wend has, or can be given, a people behind it; it gives a seat the others don't. By that test: bugbear no (grappling), merfolk no (can't walk the road), centaur and minotaur no (Large), gnoll no (a fiend), grimlock no (Blindsight), any book species no (Rule 7).
- **Not now:** a made people and a risen one. No row.
- **A creature's kind is never said aloud**, and the sheet never prints "Fey" or "Dragon" (bible rule A2). **A people's "where from" is a hook** like the Hollow King: named, pointed at, never explained, never confirmed by the Narrator (bible rule A1). Both go into the bible by PR once this is accepted.
- **What the world does with a species:** the Narrator plays it from the scene text and people's `remembers`, never as a meter. A goblin in Wendford the week a band raids the mill is the hottest seat at the table.
- A goblin hero comes by origins 4 to 6 only.

**The three peoples.** One comes from the west (the sea), one from the east (the mountains), one from no direction at all (a door). Each arrives as one stranger, the hero; only the kobolds have a place in the Wend, and it is in the firth.

- **Kobold** («кобольд»). As the valley tells it: "Kobolds work the firth's lighters on the night tides. They are small and scaled and squint in daylight. By day they sleep in the caves under Dancers' Cape, below the lord's gallows, where nobody else goes down. Saltmouth pays them by the load, and shuts its gate on them at dusk all the same. They came over the sea from caves of their own. They say they work for a dragon: the best part of their pay is sent home to its hoard, and the crew lives on the rest. They say a kobold who serves the dragon faithfully is born again as one. Nobody in Saltmouth has seen it happen. The kobolds say that is because nobody in Saltmouth has seen a faithful kobold."
  - Hooks. **K1:** the crews work the hours when the island's watch drinks, so the watch takes every kobold for a salt runner. **K2:** kobolds take their drowned back from the quarantine yard and row them out to sea at night. **K3:** a kobold crew bows to every dragonborn. A dragonborn hero meets it as the prologue's first image, at dawn on the outer quay: bow back, walk past, or ask the eldest what the bow is for. Nobody answers. At the Halfway, Ilsa asks whether the hero bowed back, and writes the answer down.
  - Never answered: whether the dragon exists; where the home caves are; whether a faithful kobold comes back; what a dragonborn is to them.
  - Owed: Mill Scene 1 (the woman at the well looks at the hero's feet); Scene 5 (putting the lantern out is this hero's hard choice, because it is the company's humans who then fight Blinded); prologue scene 2 (does the company sleep outside the gate with the hero); Ilsa's and Bel Corrin's cards.
- **Hobgoblin** («хобгоблин»). "Hobgoblins come from beyond the mountains. The valley has no mountains and says it all the same. Ask a hobgoblin which mountains, and they point east, past the hills and past nobody's land, and do not argue. People say they are kin to the goblins: taller, and drilled. They march in step, keep rank even at supper, and hire out by the company, banner and law together. To the valley a hobgoblin is a goblin that grew. To a hobgoblin, a goblin is a hobgoblin nobody drilled. The hill bands say they have no kin that tall."
  - Hooks. **H1:** Snitt in Scene 4 and Gritch in Scene 5 take a hobgoblin hero for the Hollow King's collector; the goblins don't know the truth either, and nothing is confirmed. **H2:** a company that marched in step came over the Snake's Head and held one of the breaches; the lord's men say it fought for the Free Host, the Free Host say it fought for the lord. It needs the Free Host's outline on the compass first. **H3:** hobgoblins say a company that gives back its banner has died; the Undersigned gave theirs back, so Torva or Bren asks once what banner the hero served under.
  - Never answered: which mountains; who hired the company at the breach; any link to the Hollow King beyond the goblins' fear.
  - Origins 1 to 3 fit as written. Owed: the hills deck's `goblin_scouts` and `goblin_ambush` notes (a stranger, not kin).
- **Satyr** («сатир»; never «сатира»). "Satyrs come from Behind the Door: a country, they say, or a world, and they will not say which. Each says they came through a door and names a different one: a well, a ship's hold, an inn's back stair. None has found their door again. Goat-legged and quick, they live as guests: they play, drink and eat at any table that will have them, and pay in music, never in coin. A gift to one is answered, always, and not always the way the giver wanted. They are cold in the Wend from the first frost on, and say so at every table."
  - Hooks. **S1:** Rufus once tried to buy a debt owed to a satyr and found no paper to buy. **S2:** the Wizards' Council has no law for a door it has never seen; a Council mage asks every satyr where theirs was. The handle is **"Behind the Door" / «Из-за двери»**.
  - Never answered: what or where Behind the Door is; where the doors are and why they don't open again. Bald Hill is held: no card, scene or person puts a satyr on a hilltop or by a fire.
  - Owed: Mill Scene 1 (the woman at the well says the mill is cursed, looking at the hero).
- Compass outlines, three customs (`hoard_first`, `line_held`, `gift_answered`) and a people record for the kobolds are drafted on Zoya's page and go by PR.

Owed on the lines themselves: a third pass with Vera, in which each line carries a picture and not a size (she still cannot tell halfling from gnome, dwarf from orc, or goblin from orc), and the Russian of every line.

### 4.8 Origins: twelve, three per background

Each origin is one line in the book, a background in core, and the place where the prologue finds the hero. Own words are always open; then the background follows the trade (Fighter or Barbarian: Soldier; Cleric: Acolyte; Wizard: Sage).

| # | Origin (EN) | Background | Why you are at the outer quay |
| --- | --- | --- | --- |
| 1 | "Carried a pike for a lord over the sea." | Soldier | off a ship from a far port, out of quarantine |
| 2 | "Your company was paid off at a barrel last winter. Thirty-three never came to sign. You were alive. You were late." | Soldier | looking for those who did sign |
| 3 | "Guarded the surveyors who set the border stones, and watched the stones vanish by morning." | Soldier | walked in off the flats, by the caravanserai |
| 4 | "Carried salt across the flats at low tide, past the lord's count, until a prison door shut behind you." | Criminal | let out of the Lord's Larder across the strait |
| 5 | "Ran south with a debt behind you, for the country where debts don't follow, and nearly got there." | Criminal | let out of the Lord's Larder |
| 6 | "Knew which night the island's watch drinks, and who paid to know it." | Criminal | over from the caravanserai |
| 7 | "Baked the Hearth Mother's loaves at a shrine up the coast and gave them to whoever came." | Acolyte | off a coaster |
| 8 | "Served a god from over the sea, and came to hear whether it is heard here." | Acolyte | off a ship from a far port |
| 9 | "Washed the drowned the tide brought in, and said the words nobody else on the island knew." | Acolyte | the quarantine yard, across the bay |
| 10 | "Copied maps for a council of mages, and once drew a border you had never seen." | Sage | off a ship from a far port |
| 11 | "Kept the harbourmaster's books, and know what every ship really carried." | Sage | the harbourmaster's tower |
| 12 | "Read every paper aloud for a village that couldn't, until you read one it didn't like." | Sage | over from the caravanserai |

- Criminal, Acolyte and Sage need Alert and Magic Initiate in core. They are a must.
- **Three origins are hot, and stay** («чем горячее тем лучше»). Each owes the board a row: 2, the hero's unsigned share in the lord's treasury, and Kit, who signed the lord's sheet, knows the face; 4, how the hero left the Larder is a deed Saltmouth reads; 5, who holds the debt. For 2, 4 and 5 a companion objects aloud; no origin makes the company refuse the hero.
- Origin 11: the Narrator never names a cargo the hero "knows".
- Owed: Vera's re-read of the redrafted lines.

### 4.9 Numbers, gear, and the ready-made hero

- **The numbers follow the book, and they are chosen last** (Stas, 23:04Z: «Да меняет! Но не так как ты ожидаешь: мы наоборот смотрим на то что получилось и выбираем максимально полезные для отыгрыша персонажа числа»). Nothing said in the visit moves a number while the visit lasts. When the book closes, the table reads the whole entry (species, trade, origin, the one thing, the description, the observations that were kept) and makes the picks SRD 5.2.1 leaves open so that the sheet is the hero the book describes. The aim is a hero who is good to play as written, not a price and not a reward.
- **The build is the clerk's** (Stas, 23:08Z: «Давай их тоже отдадим Клерку на прокачку. Пусть выберет лучший из возможных вариант под описание персонажа и может даже задать пару уточняющих вопросов»). He chooses everything SRD 5.2.1 leaves open at level 1 that is in scope and that core has: where each score of the Standard Array goes; how the background's bonus is spread over its three abilities; the trade's skills; the cantrips and spells, in the book and ready; the fighting style; the arms and armour. Nothing of our own with an effect in the rules, as on the card of 19:59Z.
- **How it reads.** "A strong wizard" gets Intelligence first and Strength next to it; "I sing so that people cry" gets Charisma; a hero who reads faces gets Wisdom, and Insight where the trade's list has it; a hero who talks little may carry the low score there; a wizard whose words burn first has the fire in her book. A skill no trade or past of ours offers (Performance is one) stays words.
- **Arms come from a short list.** Each trade's template lists the sets of arms and armour it can start with, every item from the SRD and in core, and he picks one. His leave to add to the world (§4.2) does not reach the pack: he never invents a thing the hero carries. The set is chosen before he writes the description, so its "Carries" line is the inventory.
- **He may ask** up to two questions of his own before the description, when the entry leaves a pick open (§4.1).
- **Who checks.** The clerk is the model that played the visit; the build is its last act, each pick with the line of the entry it rests on. Code checks every pick against the SRD's legal choices and what core has, and takes the template's for any that is illegal or missing. Nobody rolls and nothing is ruled, so Rule 4 is untouched.
- **Two limits**, so that a fitted hero can still be played: the trade's own ability never gets less than the second-best score, and Constitution never gets the lowest (Lev's finding: a wizard with 8 there stands alone at the first stop with 5 hit points).
- **The player sees no number in the tower.** The clerk never says one (§4.2), and the screen shows none. The sheet shows the result afterwards, in words.
- **The trade's template is the default and the fallback** for every pick.
- **Levels 2 and 3 are not the clerk's** (Stas, 23:17Z: «Прокачка уровней на втором и третьем уровне мы делаем сами, какая там механика только богу известно»). The table levels the hero itself on the template's `recommended` picks. Where a level leaves a real choice, the player most likely still makes it on the level-up page, with the recommended one marked (23:19Z: «скорее всего если есть из чего выбирать»); where there is none, the page only tells in words what the hero can now do.
- **Skip it all:** "Play a ready-made hero instead: Bren, a sergeant of hired blades" / «Играть готовым героем: Брен, сержант наёмников» seats today's pregen at the Mill and skips the prologue. Every other new player plays the prologue.

## 5. Vision comes into scope: the SRD as written

Core has no vision today: Darkvision is a line of data nothing reads, there are no light levels, and Blinded has no effect.

- **Light on a place:** Bright Light, Dim Light or Darkness, said by the scene's header, never by the Narrator. A Torch, a Lamp and a Lantern carry their radius.
- **What it does** (SRD 5.2.1, "Vision and Light" and "Blinded"): Dim Light is Lightly Obscured (Disadvantage on Perception checks that rely on sight); Darkness is Heavily Obscured, and a creature trying to see there is Blinded (attacks against it have Advantage, its own have Disadvantage); Darkvision reads Dim as Bright and Darkness as Dim within its range. Two blind sides cancel, so darkness bites only when one side sees and the other doesn't.
- **The Mill changes.** Scene 4's stair goes down into the dark and its fight is on that stair; the wolves and goblins have Darkvision; a human there is Blinded. The SRD's own starting equipment answers it: the Fighter's and the Barbarian's packs hold 10 Torches, the Cleric's and the Wizard's a Lamp. With the packs in the builds the company owns light by the book, and who holds it is a choice: a Torch takes a hand.
- **Owed:** Torch, Lamp, Lantern and Oil in core; the packs' lights in the four builds and the templates; a light in the header of every scene (the Mill's stair and cellar first); a place a player can ask about for the cellar's lantern.
- **Not in this:** Hide, Stealth and who has noticed whom; Blindsight; Tremorsense beyond the dwarf's Stonecunning; Truesight; magical darkness.
- **Rule 3:** light is public; a creature's Darkvision is on its own sheet, and a foe's is the Narrator's to show, never a number.

## 6. The prologue: from Cork Island to Wendford green

Stas chose the prologue's hour on 2026-12-19 (decision 0149): the short road of the first draft, carrying Astra's "The Lodger's Birthday" at the Halfway inn. Dropped with it: the island's rats, the fare haggle, `word_sent_ahead`, the check that must fail, and the Lodger's tales of past feats. The whole hour as one player lives it, with Vera's blind read, is Zoya's prototype of 2026-12-19 (the PR's comments). Astra wrote the seven scenes on 2026-12-24; on Zoya's read of them Stas settled, by cards the same day, the refused mark, Hannah's third answer, the thief's stable, the lost yard, the lighterman's shout, the afternoon cord, where the Lodger stays and how the companions learn their part. The party's cards get no new late-20th-century item for now.

### 6.1 The route

One start place, the outer quay on Cork Island, and the origin says in one opening paragraph how the hero came to stand on it. From there the road is the one *Fair in Wend* already drives:

Cork Island → lighter up the firth, half a day → **Saltmouth**, the quay gate → lower road, 14 miles, told → **Midwend**, the Halfway inn → river road and bridge road, 26 miles with the carters, told → the Millbeck bridge, empty → **Wendford** green, market morning: *The Silent Mill*, Scene 1 as written.

About an hour after the book, written as text scenes (0115) through the story factory. In the story it is about four days. **The 40 miles are told, never travelled through the engine**: a `travel` along the bridge road would draw *Fair in Wend*'s `once` bridge card and spend it.

| Scene | Minutes | Who | What happens | Endings (deeds) |
| --- | --- | --- | --- | --- |
| 1. The outer quay and the lighter | 3 | the hero alone | The face rides up the firth in the harbourmaster's leather tube. The lighterman offers to shout the hero's name ahead to the quay; the gate answers it in Scene 2. No roll | none |
| 2. Saltmouth, the quay gate | 6 | the watchman; the companion who stayed | The watchman holds the two drawings up beside the face and keeps the other (§4.6). The companion who stayed has waited at the gate with the dragon's red tail: the company needs a fourth for its back end. Ilsa's paper for the newcomer (Kit's on Ilsa's routes) is read aloud to the last line and the hero's mark goes under the three, or the hero refuses it and carries the tail anyway | `signed_the_tail_paper`, which Scene 6 reads for the share; or `walked_with_the_tail`: unsigned, no advance and no share, and the paper is offered again at the wagon |
| 3. The Halfway yard | 9 | Hannah; the show; Jessa; Edna | The yard, the bed, the Lodger; the rehearsal in the tail with the cord that drops the dragon; a hemp cord under Edna's cart, and a hero who follows it in the afternoon may settle the sack before the birthday; Hannah's question at the bar, "If anyone asks, have I seen you?" | `told_hannah_never_saw_you` / `told_hannah_she_may_say` / `told_hannah_say_nothing`; a hero who stays silent writes no deed, and Hannah keeps her custom of telling nobody who sleeps under her roof (Stas, card, 2026-12-25); a fight in the afternoon that the company loses writes `midwend_yard_lost` and ends the prologue |
| 4. The birthday, and the cut | 16 | the yard at dusk | The Lodger "kills" the dragon at his birthday while goblins cut into it from outside for Edna's rye; the hero holds the cord. A fight: a Goblin Warrior and two Goblin Minions against the company of four. The thief with the sack yields. If the afternoon settled the sack, the ending follows what was seen then, and the birthday plays without the cut | the show's endings: `midwend_returned_both` (the thief stays in Hannah's stable, her problem), `midwend_spared_thief`, `midwend_bought_rye`, `midwend_rye_owed`, `midwend_rye_returned`, `midwend_show_over`; and `midwend_yard_lost`, which ends the prologue (Consequence 4: the engine settles each fate, and Edna at the Mill's well reads it) |
| 5. The crown and the lantern | 6 | Hannah; Jessa | Hannah lifts the lantern: "Somebody might know him this year." Jessa saves "to buy him. So nobody else can." | `lodger_crowned_again`, `words_said_over_the_lodger`, `claimed_the_lodger`, `bought_the_lodger`; claimed or bought, he stays at the Halfway in Hannah's keeping, under the buyer's or the kin's name |
| 6. At the wagon | 6 | the company; the carters | The show's pay; a short rest; **level 2** and the level-up page. The carters going up the valley hire the company as escort: Ilsa reads the paper aloud (Kit on Ilsa's routes) and the hero writes one line of their own; a hero who walked unsigned is offered the company's paper again beside it (Stas, card, 2026-12-25): a mark now writes `signed_the_tail_paper` and gives a place from that moment, with no advance and no share of the show; a second refusal stays open, and the carters write the hero onto the escort paper on a line of their own, undersigned but not one of the Undersigned | `escort_paper_marked`: a marker; a late mark writes `signed_the_tail_paper` instead, since an ending remembers one deed, and every reader of the marker also takes it |
| 7. The road, told, and the green | 2 | | The show turns back to Saltmouth. Two days with the carters, the bridge empty, Wendford green | Scene 1 opens |

- **The company writes its own paper, for every contract.** New lore: the Undersigned take no work on another's paper. They write it themselves, read it aloud to the last line, and everyone who is party to it marks it: a merchant, a reeve, a carter, a newcomer. Ilsa holds the pen, never the hero; on the four routes where she owns the show (Wizard, Sorcerer, Warlock, Bard; new-trades-design §4 answer 6) Kit writes the company's paper and reads it aloud himself, to the last line. Owed, by PR: the lore's "The custom" and "Reading and papers"; the openings of *Fair in Wend* and *The Way Back*; the four cards in each pack; the Narrator's paper rules; the Mill's Scene 1.
- **The hero's own line in the escort paper is remembered across adventures** (Stas, card, 2026-12-19). That needs a Narrator memory that outlives the run: the Narrator-memory design (decision 0146 on its PR) owes it; until it lands the line lives to the end of the prologue.
- **The newcomer's sleeve stays bare.** The seven crosses are the sheet's.
- **One roll with a stake may come before the fight:** a close look at the Lodger. Its success says, and only says: "He never drowned. Something kept him the way peat keeps things. How long, the skin doesn't say." Its failure shows what everyone sees.
- **Goblins before Scene 1: yes, with no names.** No band's name, no mill and no Hollow King is said aloud; the thief's "he" stays unnamed. They are another band, with plain teeth. Nothing of the miller's debt comes before Scene 1.
- **Limits:** the party crosses the Millbeck bridge in one clause and finds it empty; Saltmouth meets no Brannock, Fenn or Rufus and stays off the fair gate; Osric hires on the green. Blood spilled in Hannah's yard is played in the moment and writes no deed.

### 6.2 Companions by the role the hero leaves

The hero starts alone. **The one who shares the hero's trade left the company this autumn, days ago, at Saltmouth, and now owns a travelling show's dragon**: they play its knight at the Halfway, are in the scenes but never in the fight, and turn back down the valley with the show. One of the others stayed in town to find a fourth hand; two went ahead to the Halfway. The lore owes one clause ("until this autumn").

| The hero's trade | Not in the party: owns the show | Met at Saltmouth | Met at the Halfway |
| --- | --- | --- | --- |
| Fighter | Bren | Kit (heals) | Torva, Ilsa |
| Barbarian | Torva | Kit | Bren, Ilsa |
| Cleric | Kit | Bren (covers) | Torva, Ilsa |
| Wizard | Ilsa | Kit | Bren, Torva |

Kit is a Paladin, not a Cleric; he took Maren's seat as the healer (CHR-19), so a made Cleric takes his.

How the table seats the company scene by scene, who the one who left is in the scenes, and how the table passes to the Mill: `prologue-party-and-handoff-design.md` (Accepted 2026-12-28, decision 0169).

One balanced party of four sets out for the Mill, every time, with no new companion to write; a companion who dies on the way stays dead, and the Mill opens with the three who arrive (`docs/design/prologue-party-and-handoff-design.md` §10 Decision 6, Stas's card of 2026-12-28; API-122). **Bren played by the table is "he"** (Stas, card, 2026-12-19): the card for AI play carries the pronoun, and a human playing Bren still chooses. **The companions learn their part from their cards** (Stas, card, 2026-12-24): each companion's card gets a short prologue note for each route (who left, the show, the paper, the gate), in the card's voice. A scene gives a companion a situation and a want, never a line or a memory; the Narrator never speaks for one. Owed: three cards say "Bren's call" and become "the company's call"; the Mill seats the human as `bren` in `adventure.json` and Scene 6 says "Bren, else the first living character".

### 6.3 The people of the Halfway

- **Hannah** keeps the Halfway alone: no husband, no daughter. She wears a black leather biker jacket, "slightly rumpled but still looking great" (Stas); World 6 allows a thing that is not old. She refuses aloud to say who sleeps under her roof; she lies for a guest only when the guest asks her to, and whether the asker sees through it is the engine's Insight. The song of the drummer she saved: he came back this spring, after the war ended last winter, and the men who chased him were the lord's. She is a person of the valley's roster (`npcs.json`) with names in every case, look, heard, `remembers` keyed on the deeds above, Jessa named as who pays, and a compass cell; *The Way Back* gets a stop at Midwend, a scene or a road card, where she meets the company and reads them. Her own story comes later.
- **The Lodger** is an unclaimed dead man kept seven years on a bed in the yard, priced at his tab, with a birthday each year. He is a bog mummy: he does not smell, and the Narrator never says what he is. He does not rise in this hour. The tab is a holder in the ledger first, and every line about money is written to its figure. A Cleric hero's Turn Undead at level 2 is never pointed at him; the board keeps it for his later story.
- **Jessa** (Edna's daughter, eleven, a nylon windbreaker) sells seats behind the wagon and saves to buy him: "I've got enough now. For what he cost when he was three."
- **Edna** (a faded orange polka-dot headscarf) rides up the valley with the carters and is the woman at the well in Scene 1, where she speaks by the show's endings. On `midwend_spared_thief`: "I got my rye back. The thief they let go." The road shows her grudge before the well does.
- **The map:** a crossroads below the Halfway, where the roadfolk's painted carts turn off onto a track that leaves the map's edge; the Dead Man's margin note marks it and does not say where it goes. *Fair in Wend* passes the Halfway "late in fair week", not "the night before the fair".

### 6.4 Levels

The Mill is budgeted for four level 2 characters and stays as it is. The prologue takes the hero **from 1 to 2**; the companions are level 2 already. **Story XP is awarded at a scene's ending** (E1); the fight's share is small (a Goblin Warrior and two Goblin Minions, 100 XP across four), so the endings carry the rest to 300 on every path, the peaceful ones, `walked_with_the_tail`, `told_hannah_say_nothing` and a sack settled in the afternoon included; a scene closed without a deed (silence at Hannah's bar) still pays its story XP at its close. The Mill's own end brings the whole party to level 3.

## 7. What it takes to build (no rows yet)

| # | Where | What | Size |
| --- | --- | --- | --- |
| E1 | contract + engine (Rule 1) | A quest's or scene's `on_end` awards story XP, written by the engine with the deed (`xp_awarded`, reason `story`) | S |
| E2 | data | Four class templates at level 1: the default for every pick, the sets of arms each trade can start with, and `recommended` picks for levels 2 and 3 | S |
| E3 | core (Rule 6) | Halfling, Dwarf, Orc, Goliath | M |
| E4 | core | Elf, Gnome, Tiefling with lineage spells | M to L |
| E5 | core | Alert and Magic Initiate (Criminal, Acolyte, Sage work) | M |
| E6 | overlay | The goblin species from SRD pieces | S |
| E7 | table (after cutover) | The answers write `characters/<id>/`; the party fills by role; the hero is seated at Scene 1 | M |
| E8 | nat20-app | The arrivals book page, the level-up page, the skip line; the hero's doodle where the face will be (E19) | M |
| E9 | content | The prologue's six scenes as text scenes and the road told (§6.1), with their endings and story XP; Hannah, Edna, Jessa and the Lodger in `npcs.json`; the Lodger's tab and the show's and escort's pay as ledger holders; the Midwend stop in *The Way Back*; the crossroads and its margin note on the map; *Fair in Wend*'s "late in fair week"; the lore clause and the cards' "company's call"; the company's own paper through the lore, three packs' openings and cards; Edna at the well in Scene 1; the rows the hot origins owe | L |
| E10 | content | Only with the goblin: one line in five of the Mill's six scenes (Scene 6's "the goblin" becomes "the prisoner"; in Scene 3 the one who yields begs the hero in Goblin; Gritch opens with "The village hires goblins now") and a pass on the hills deck's 13 goblin mentions | M |
| E11 | core, then contract + engine (Rules 6 and 1) | Vision by the SRD as written (§5): light levels on a place; Torch, Lamp, Lantern and Oil; Lightly and Heavily Obscured; Blinded's effect; Darkvision read; a scene's light in its header and in the state; the class packs' lights in the builds | L (2 PRs) |
| E12 | content | A light in every scene's header across the three packs; the Mill's stair and cellar; the cellar lantern's place | M |
| E13 | overlay | The kobold, hobgoblin and satyr species from SRD pieces (Pack Tactics, Sunlight Sensitivity, Magic Resistance as the SRD's stat blocks word them); a creature's kind never printed on the sheet | M |
| E14 | content | The three peoples: a "Strangers in the firth" section of the lore, a people record for the kobolds, three customs, compass outlines (bible, by PR), the safe hooks (K1, K2, H3, S1) and the lines the Mill, the prologue, Ilsa's card and the hills deck owe (§4.7) | M |
| E15 | table (after cutover) + app | The description and the entry (§4.6): two lines from the model, the third from the chosen arms by code; own words in place; the entry saved as `look`; read by the Narrator, the companions and the drawing | S |
| E16 | its own task | The hero's drawn face on Seedream 5.5 with our fal key, drawn by the table server (decision 0143; a ChatGPT sign-in can't make images): a bench of the drawn style on the thirteen species, two drawings by the quay gate of scene 2, the silent fallback to the outline | M, outside this design's count |
| E17 | data, then table (after cutover) + app | The visit (§4.1 to §4.4): the form of seven fields and the check that it is filled before "Sign."; the thirteen written lines and the lines on species, trades and origins, with their objections, both languages and both genders; the clerk's prompt with his leave, his voice rules and his written lines; the offered answers after every "but" and after every answer he gives for the hero; the reading in two parts; the one strike | M |
| E18 | table (after cutover) | The build (§4.9): the clerk chooses the scores, the background's bonus, the skills, the spells, the fighting style and one of the template's sets of arms, each with the line of the entry it rests on, and may ask up to two questions of his own (§4.1); code checks the picks against the SRD's legal choices, what core has and the two limits, and takes the template's for any that fails | M |
| E19 | content (nat20-studio), then contract + table (Rule 1), then nat20-app | The hero's doodle (§4.6, decision 0150): the 104 picked figures baked into `portraits/heroes/` by a studio PR and a lock bump; `doodle` on the book's page with its fixture, named to the art gate; the app draws it at the head of the hero's page, light and dark (CON-110) | S to M (3 PRs) |

About 16 PRs plus content, the face and the doodle (E19) apart. Thirteen species where core has two is the largest single part; a first build can ship the nine and the goblin and add the three peoples next without changing the design. Table code lands after the Rust cutover (0118). Yan prices it on Stas's yes.

### 7.1 Exit rows, first cut (decision 0080: each names its lowest layer)

| # | Row | Lowest layer |
| --- | --- | --- |
| 1 | Every trade template builds at level 1 with every species and levels to 3 on `recommended` picks alone | a test with no model (engine) |
| 2 | A quest end with story XP logs `xp_awarded` and opens the level-up when due; the Narrator has no way to set it | a test with no model (contract fixture) |
| 3 | For each of the four trades the party at Scene 1 is four, with the other three trades in it | a test with no model (table) |
| 4 | Every written answer in the visit has its written line in both languages and both genders; "Sign." is never offered while one of the seven fields is empty, whatever the order; a struck observation is absent from `look`; the species word and the carried line cannot be changed by own words | a test with no model (table data, and the form check) |
| 5 | In Darkness a creature without Darkvision attacks as Blinded and one with it does not; a lit Torch ends it within its radius | a test with no model (core, then a contract fixture) |
| 6 | The prologue's scenes play from the outer quay to Wendford green and end at level 2 on every path, the fight's and the peaceful ones, with no `travel` on the bridge road | a live run smaller than the exit run (`play:scene` on the prologue's scenes) |
| 7 | On own words the model's clerk keeps his voice rules: his pen words, no number, no rules word, nothing taken back | a live run smaller than the exit run (the visit alone, a fixed set of answers) |
| 8 | A made hero plays the prologue and the Mill in one sitting; every roll cited; no narration contradicts the hero's species, trade, origin or entry | a full run |
| 9 | A first-timer makes a hero and reaches the green asking nobody anything | a person (Vera on the pages first, then a friend) |
| 10 | Every legal build stands at level 1 for every species, trade and origin; an illegal or missing pick falls back to the template's; every spell, style and item picked is one core has; the trade's own ability is never below the second-best score and Constitution never holds the lowest; the description's "Carries" line equals the inventory | a test with no model (table, over generated picks) |
| 11 | On a fixed set of entries the build follows the book: "a strong wizard" has Strength next to Intelligence, the one who talks little has Charisma low, "Burn." puts the fire in the book, "a bow" puts a bow in the hands; he asks no more than two questions of his own, and none with a rules word | a live run smaller than the exit run (the visit and the build alone) |

## 8. Checks

### Scope litmus: what Stas would type at the table

| Phrase | Answered? |
| --- | --- |
| «Хочу играть эльфийкой» | Yes, after E4 |
| «А можно за гоблина?» | Yes, after E6 |
| «Пусть её зовут Ната, она возила соль через отмели» | Yes: name, «она», origin 4 or own words |
| «Я сильный маг» | Yes: written down as said, with an observation; when the book closes, Strength gets the best score the Wizard can spare (§4.9) |
| «Я такого не говорил» | Yes: "Noted", the detail goes in, and he adds |
| «Вычеркни это» | Yes: one, after the reading |
| «Что я теперь умею?» | Yes: the level-up page and the sheet in words |
| «Давай сразу к мельнице» | Yes: the ready-made Bren |
| «Я вижу в темноте?» (an elf in the cellar, the lantern out) | Yes, after E11 |
| «Я хочу спрятаться за ящиками» (a halfling) | No: Hide is out of scope |

Nine of ten.

### What has been read, and what has not

Verbatim pages are in the PR's comments.

- **Vera on four answers turned to the body** (2026-12-15, asked by Stas, who called the clerk a character for the Appetite voice; one read alone and one blind side by side with the visit as it stood, in each language): she kept the visit as it stood as a whole, because the draft ran eating and the stomach through the page seven times ("by the third mention of the stomach I could hear the writer working"), and chose the same four of its answers in both languages, which are now in §4.4 and §4.5: the eyebrows for the trade («Смеялась вслух»), "a line for the eyebrows", the smith ("He spits before every comma." "That one is the best line on either page"; «Это лучшая строка во всём файле») and the ear and the nose in the description («Так замечает живой человек»). Side by side the barn failed in both languages, against round 17 below: "Which barn? He means the barn he imagined, but it reads as if I had already burned one"; «Какой сарай? Я ничего не жгла, а меня уже обвиняют». Left from these reads: "A man who sees an ear sees the mole"; the line the read-aloud now gives the village is new and unread; the black tongue, the name that "eats well" and the stomach that answers for silence were refused in both languages and are not here.
- **Vera on the clerk's own questions** (round 17; the whole visit with the Wizard's question in it, and the Fighter's beside it): a passenger "nowhere"; the words question "wasn't one question too many, because it follows straight from the barn", and "Burn. Then the barn stays in the book." "landed in both languages. It brought back his barn line, and I felt he'd caught me." The mole with no "but": "It felt good, short and dry: he took my word." The village's second sentence: "He's on my side, quietly: the village lost something." Fixed from her read: "keep you whole" and "carry you off" made her pause (now "shield you", "get you out"); "when it starts" was bare (now "when the fighting starts"); "as well since" first read as "also" (now "half so well since"); the Russian gloves had lost their cut fingertips; "His eyes go back to the book" (the eyes "walk off on their own"). Left: "Now it's you" is flat in English beside «Теперь похоже»; «держу удар» means taking a blow, not standing in front; «Кто-то пореже» again.
- **Vera on the visit before that** (round 16, asked by Stas before the merge; read before six small fixes from it): "A book", not a form: "It tipped at 'Good name…'. From then on it was a person writing me." A passenger "nowhere. Every choice was mine." Length "about right. I wouldn't cut anything." She learned arguing "at once" from the first offered answer, correcting from "No. Write: …", the reading and the strike from the offered answers. "Yes, gladly, with my tea. There was no moment where I'd have closed the laptop." Her one warning: correcting the description got her hunted for the mole, "one more punishment for speaking up, and I'd stop speaking up." Stas's rule of 22:52Z answers it: a neutral thing gets no "but", and the mole is now only a mole. She has not read that change, the village's second sentence, or any line of the third kind. Also left: she would like to know the strike is only one before she chooses; "Someone rarer" / «Кто-то пореже» she cannot picture; the Russian trade lines are stiff (owed with the third pass). Fixed from her read: the tavern debts in English, the harbour due, the book turned back to him before he reads, the strike named for the whole line it removes.
- **Vera on the form with the guess of the past** (round 15, before five small fixes from her read): never fully a passenger; length "about right"; "she" from the name "took nothing from me"; his guess of her past "I liked it. It took away my own invention, but his was better"; the description "I liked it, especially the ink on both hands"; the strike "a real choice"; "Nobody has told the goat": "I laughed". Seven remarks in a page are "slightly too many, but only slightly", and "Just as you say" five times let her "hear the machinery" (fixed: he now says it twice). Not clear to her: whether striking "wanted, by the mole" removes the mole too.
- **Vera comparing five versions of the visit side by side** (asked by Stas, 22:36Z; shuffled, unlabelled): she ranked this form **last** and the 22:06Z form with the goose and the swan first. Her reasons against this one: it is "the longest and the most like a form"; where he guesses her past and writes her description "I have already become a passenger"; "I'll put 'she'" "pulls me out of the harbour and into a form with tick-boxes". She also wants the animal back ("The goose is a living creature that looks at me, hisses and follows me. The mole is a line on a page") and "a little explanation, in the clerk's own voice". Her three best lines across all five: "She says the same of you", the swan ("They hang for that"), and this form's "Nobody has told the goat". One flaw of that packet counts for this form: the species and trade answers were shown to her as placeholders, and that is where she "almost" closed the laptop. Her read is a litmus, and it goes against three of Stas's decisions of the same evening (no goose, nothing explained, more leave for the clerk); it was put to him as it stands. His answer (22:43Z): the leave and "That you?" stay, the guessing goes, and the visit above is changed on that. She read the result in round 16, above.
- **Vera on the form before the clerk's leave** (round 14): never a passenger; "I chose every time, and the choices answered back"; "This is the first game opening that gave me a person instead of a form."
- **Vera on the lines** (rounds 10 and 10b): of the thirteen, her own favourites are "Remind me. Who?", the funerals, the coin and the blind man, the glazier, the grandfather's keys. Her warning, kept as a rule of content: a mark the Narrator never plays is a broken promise, so each line needs one place before level 3 where it plays.
- **Vera on the face** (round 7): "Nothing here would make me quit."
- **Zoya**: the route, the companions, the origins, the three peoples and the face hold against the lore and the bible, with the fixes folded in above. She has not read §4.3 to §4.6 in this form.
- **Left open from Vera, for Stas if he wants them:** «Записано» reads to her as a calque of "Noted" (she would expect «Пишу»); "stood surety" is archaic; the English "column" first read as a newspaper's.

### Patterns kept from the "Old Greg's Tavern" screenshots

Kept: a name field with three suggestions; a backstory in own words or one suggested. Dropped: bare numbers (HP, AC, dice, modifiers), skill bars, relationship labels, equipment slots, a survey mid-play.

## 9. Open, and what here is not yet Stas's word

Nothing is on a card with Stas. The question that was ("does anything said in the visit move a number?") he answered at 23:04Z: yes, and the other way round, after the visit and from the whole entry (§4.9, decision 0121).

**Drafted by the thread or its agents, standing until he says otherwise:**
- Two fences on the clerk's leave to add to the world: he adds and never erases what the map or the lore already holds; he never brings a name out of Wizards' books (Rule 7).
- The clerk's voice rules and written lines in §4.2, as Zoya wrote them and as the later decisions changed them.
- How the model's clerk tells the three kinds of answer apart in a player's own words; the five drafted lines of the third kind (§4.4).
- The reading of «плюсы в карму» as words: a kindness is a line in the entry that the Narrator plays in the hero's favour, and nothing is counted for it by itself. Like every line of the entry, it is read when the numbers are chosen (§4.9).
- That the clerk's favour shows only in what he writes: his manner stays dry and he is never warm (the never-list of §4.2 was "is friendly", and now says "is warm in manner").
- That no spider, web or thread appears on the clerk as a thing (Zoya's fence for Arachas). The spidery fingers are Stas's.
- In §4.9, everything but the two rules themselves (the numbers follow the book and are chosen last; the build, spells, style and arms included, is the clerk's, and he may ask a question or two): that code checks him and the template is the fallback; that arms come from a short list in the template and he never invents a carried thing; the two limits; that the low score may follow the entry; that the player sees no number in the tower.
- That his own questions come before the description, are at most two, and are never fields of the form; the two drafted questions of §4.1.
- That the table checks the seven fields rather than the order, and the twelve first lines on species, trades and origins in §4.4.

**Decision 0147 (answers written for this hero), drafted by the thread:** that the answers ride on the turn that picks the question; three per question, four for the trade; the anchors (a species id, one of the twelve origins); at least one claim against the hero at the one thing; the written pool as the fallback and the no-model test. Owed: Vera's read of whole visits on the model, side by side with the written pool.

**Proposed, not in force (2027-01-02):** `clerk-freedom-design.md` and decisions 0189 and 0190: the clerk's line on every answer and his words for each question become his own, and after his line the scenes' suggester offers three replies. §4.1 to §4.3 stand as written until Stas says how far.

**The hero's doodle (§4.6, decision 0150):** Stas asked for a doodle for every people, trade and he / she, steered the drawing round by round, chose the final figures (2026-12-19: the second sheet wherever a hero has one, nothing drawn anew) and accepted the hand-off with his `/lgtm` on table #875. Drafted by the thread and standing until he says otherwise: which take stands for a hero where he named none; that the doodle stays in the book once the face is chosen; that a hero spoken of as "they" takes one of the two figures by the name; that the figures are baked for the light and the dark page.

**In §6, drafted by Zoya and not yet Stas's word:** the words of Ilsa's paper for the newcomer; the inn's sign; the yard's theories of why the Lodger does not smell; Jessa paying the Lodger's tab "on account"; the endings' names; the minutes per scene. The fair stays at Saltmouth (Stas, card, 2026-12-19 21:44Z).

**Owed before rows, none of it a question:** the clerk's line for each of the thirteen species, four trades and twelve origins (twelve are drafted); a written objection and its answer for each of the thirteen lines; one place before level 3 for each of the thirteen marks; the third pass on the species lines and the Russian of every line, with Vera; the rows the hot origins owe, with the prologue; Zoya's read of §4.3 to §4.6; the bible PR (A1, A2, and her two: a cost written on the human's character names what was paid, never a fault they did not claim; a people's sign belongs to that people); the scope doc `docs/scope/your-own-hero-scope.md`; Yan's price.
