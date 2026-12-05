---
type: Task
id: MAP-43
title: "The 47 remaining problem blocks, Rufus and the bog-wife as creatures, and the alehouse remembers knew_of_the_toll_men"
pri: P1
dest: Ours
size: L
state: todo
area: "7. Maps and scenario (E7)"
---

Design §6, §7 and §15, PR 2b; Stas, 2026-11-28, question 8 («Восемь и Руфус и болотница делаем») and question 9 (the problem blocks inside the milestone). Without a problem block the Narrator has no deadline and no list of settling acts.

Done means:
- Each of the 47 drawn scenes not written in MAP-41 has `ask`, `ask_ru`, `if_nobody_acts`, a `settled_by` per choice and a `because` per deed a choice's `if` or `unless` reads, by Zoya.
- Rufus and the bog-wife stand as neutral creatures with `npc` in their drawn scenes, on SRD stat blocks Zoya picks (Rule 7).
- `fw_wendford`'s `alehouse_talk` success remembers `knew_of_the_toll_men` instead of the unread flag `heard_of_the_toll`.
- From decision 0116 (characters design §6.8, §7 q9): the same rewrite turns the deck's 47 DM notes that name a companion ("Maren speaks for mercy", "Bren speaks: they swung first") into stances a seated AI takes ("the companion who keeps mercy to the yielded"), so no note lands on an empty chair or speaks for the human's character. `pack:check` refuses a drawn scene whose text names a party member by any of their `names`: test, no model.
- Zoya's board check and Vera (fallback) on the asks that change, quoted in the PR.

Check: `pack:check` passes rule 14 on all 50; the generated files stand Rufus and the bog-wife: test, no model. Zoya's board and Vera: a person.

Waits on: MAP-42.

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 35 to 50 USD, from MAP-41's three timed examples; Stas's review 0.75 to 1.0 h (content in both languages).

2026-12-05, decision 0116 (`docs/design/characters-design.md` §6.8 and §7 q9, table #617; Stas 10:40Z, as recommended): the 47 notes that name a companion become stances in this rewrite, not in a pass of their own, with a `pack:check` that refuses a party member's name in a drawn scene. Price 38 to 55 USD (was 35 to 50: a phrase per note, by Zoya in the same pass, and one check); Stas's review 0.85 to 1.2 h (was 0.75 to 1.0). Who hands a stance to a seated AI is not in this row: the design says the table does, and no row builds it yet.
