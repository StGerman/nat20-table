---
type: Task
id: MAP-47
title: "The party joins the world: one record and one card per member in worlds/wend/, the pack keeps handle and seat"
pri: P2
dest: Ours
size: M
state: todo
area: "7. Maps and scenario (E7)"
---

Characters design §5 A, §6.2, §6.3, §6.7 and §6.9 items 1 and 5, PR 1 (decision 0116). Today the party is written three times, once per pack (`party[]` in the Mill's `adventure.json` and both Wend `campaign.json`), with 12 card files that have drifted (Torva's road line is in Fair in Wend only) and no look in the Mill.

Done means:
- `worlds/wend/party.json`: one record per member with `handle`, `pregen`, `name`, `name_ru`, `names`, `pronouns`, `look`, `look_ru`, as §6.2. Bren has no `pronouns`, and his record says why in its `_comment`: the human plays him their own way (§7 q6).
- `worlds/wend/cards/<handle>.md`: one card per member, today's text word for word, except Torva's: her road line goes into her one card with "On the road," cut, so all three packs read it (§7 q3). The 12 pack cards go.
- Each pack's `party[]` keeps only `handle` and `seat`, in its order; `card`, `names`, `name_ru`, `pronouns`, `look`, `look_ru` go.
- Every reader of a pack's party gets the same fields as today from the record by handle (the skeleton reader can fill them, as `withPeople` does for people): the AI player's prompt, the human's suggest and describe helpers, the Narrator's and the judge's names and pronouns, the name matcher, the people book.
- `pack:check` item 1: every `party[]` handle has a record and a card whose `# ` heading is its `name`, and the pregen's `name` equals it; every card has every section, as today. Item 5: the first scene's `pregen` for each handle equals the record's, until text scenes generate it.

Check: `pack:check` refuses a planted pack for each of items 1 and 5; each AI player's prompt is its one card, and the Narrator's pack text still carries every member's names, pronouns and look: test, no model. Torva's line in the Mill and The Way Back is read by runs already planned (AGT-160's Mill runs, AGT-165's Way Back half): a full run, no run bought for it.

## Status

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §8, after Stas answered its §7 (10:05Z, «по вопросам все Ок идем по рекомендациям»). Lands only after table #617 merges. Price 25 to 35 USD (between MAP-41's 12 to 14 and MAP-42's 30 to 32: 12 cards to 4, three party blocks, one reader, two checks); Stas's review 0.5 to 0.75 h. Open table #614 copies Wend's looks into the Mill's `party[]`; this row replaces those copies with the record whether it merges first or not.
