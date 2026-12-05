---
type: Task
id: MAP-51
title: "The company written once: worlds/wend/company.md, cards without the world, and each character's tie to Wend"
pri: P2
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §6.2 (the card is world-free; the world ties a character to it) and §6.8's lore line (decision 0116). Today the Undersigned's sheet, sign, custom and reading rule sit in `lore/the_wend_valley.md` and again in every card's "With the party", which also names the other three; and the lore's line on how Torva, Maren and Ilsa read assumes Bren is the human.

Done means:
- `worlds/wend/company.md`, written once: the sheet, the sign, the custom and the reading rule, moved from the lore and the cards. Under each character's name, what ties them to Wend: their compass cell, the customs they keep and bend, their line on the company's sheet and how they read, today's text for the four.
- Each card's "With the party" without the world and without names ("follows whoever calls the fight", "teases whoever keeps the notebook"); any other world-bound line of the card (Torva's "the company's marching song") the same way.
- The Narrator and every AI player read `company.md`. The Narrator gets a character's lines under their name only when an AI plays them, so it never says how the human's character reads, whoever that is.
- `pack:check` lists a character with no lines in `company.md` as owed, as a missing face is listed (§6.2), and refuses nothing for it.

Check: each AI player's prompt holds `company.md` and its card, and no card names another character or the company; with Torva at the human's seat, the Narrator's text has no line on how Torva reads and has Bren's: test, no model. Zoya reads `company.md` and the four cards against the bible: a person. The prompts change for every AI seat, read by runs already planned (AGT-160, AGT-165): a full run, no run bought for it.

How a stranger joins the Undersigned is not here: decided later, with the editor (§7 q8).

Waits on: MAP-47 (the cards in `characters/`); after MAP-48 and MAP-49, which change the same `pack:check` file.

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §6 v2 (Stas's three inputs, 10:30Z, and q8, 10:40Z), split from MAP-47: that row is a move a test checks word for word; this one is new prose by Zoya that changes every AI player's prompt and the Narrator's lore. Lands only after table #617 merges. Price 15 to 22 USD (lines moved from the lore and four cards, four "With the party" sections rewritten, one prompt part, one seat filter, one listing, Zoya's read); Stas's review 0.5 to 0.75 h (prose that goes into the prompts). The one row of the five that can wait without harm while Wend is the only world and the four the only table: if Stas wants it later, it moves to `tasks/backlog/` with q8.
