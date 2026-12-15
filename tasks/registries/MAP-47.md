---
type: Task
id: MAP-47
title: "Characters are anyone's: characters/<id>/ with build, header and card, world.json's default table, and the packs' party[] and cards/ go"
pri: P2
dest: Ours
size: L
state: partial
area: "7. Maps and scenario (E7)"
---

Characters design §6.1 to §6.3, §6.7 item 1 and §6.9 step 1 (decision 0116). Today a character is a pregen in `pregens/`, a `party[]` record in each of three packs and a card in each pack's `cards/` (12 files, drifted: Torva's road line is in Fair in Wend only), and the pack, not the table, says who sits.

Done means:
- `characters/<id>/` for Torva, Bren, Maren and Ilsa: `build.json` is today's pregen word for word, its `id` unchanged (`barbarian_l2`), so no scene, fixture or test scene changes; `character.md` is a header (`name`, `name_ru`, `names`, `pronouns`, `look`, `look_ru`, §6.2) and today's card as its body. `pregens/` goes. Both readers that resolve a build id to a file today as `<pregens dir>/<id>.json`, the server's `adapter/pregen.rs` `read` and the table's `pregenSheets` in `game/src/play/run.ts`, resolve it instead to the `characters/*/build.json` whose `id` it is (a scan of the folder, refused on two builds with one id), and so does every known-id list; protocol.md §2.1 and §2.2 say so (no wire change; the PR says why the contract is unchanged).
- The cards: one per character, today's text word for word, except Torva's road line, in her one card with "On the road," cut (§7 q3). Bren's header has no `pronouns`, and the record says why: the human plays Bren their own way (§7 q6).
- Torva's `look` is world-free: "an old marching song" for "the company's marching song" (§6.2).
- `worlds/wend/world.json` holds the default table: `party` in seat order, `human` (§6.3). The play command names who sits: the human (`--play`, as today) and the AI seats in order. A character today's first scene does not stand is refused in one plain line; a first scene that seats whoever the table names comes with the editor (§7 q8).
- Each pack's `party[]` and `cards/` go, the Mill's included: the Mill stays in `scenarios/` until MAP-50's conversion, but its skeleton reader and `castParty` change here with the others, taking the seats from `worlds/wend/world.json` (its `site` is Wend) and the rest from the characters, so no Mill run loses an input. Every reader gets today's fields from the character by handle: the AI player's prompt, the human's suggest and describe helpers, the Narrator's and the judge's names and pronouns, the name matcher, the people book.
- `pack:check` §6.7 item 1: every character has a build, a header whose `name` equals the build's, and a card with every section; each first scene's `pregen` for a handle equals that character's build `id`.
- A face is not moved here: `face.jpg` lands with MAP-49, beside the art route that finds it.

Check: `pack:check` refuses a planted character for each part of item 1; a table named on the play command seats in its order and refuses a character the first scene lacks; the engine builds all four from `characters/`; each AI player's prompt is its one card; the Narrator's pack text still carries every member's names, pronouns and look: test, no model. Torva's line in the Mill and The Way Back is read by runs already planned (AGT-160's Mill runs, AGT-165's Way Back half): a full run, no run bought for it.

Not here: `worlds/wend/company.md` and world-free cards (MAP-51); the lore line that assumes Bren is the human goes with them, since it is one of the lines MAP-51 moves under each name.

Waits on: table #604 (MAP-45, the text scene reader), which changes the same pack reader.

## Status

partial (2026-12-15, part 1, pulled into the own-hero build by Stas's card «Pull MAP-47 in first», 2026-12-14 22:30Z, so a made hero and a companion are read the same way): the four builds are `characters/<character>/build.json` word for word, ids unchanged; the engine's `adapter/pregen.rs` `read`, the table's cast (`live.rs` `classes`) and the digest's `pack_party` find a build by its `id` (`nat20_api_server::paths::find_build`, refused on two builds with one id), and so does the known-id list; `pregens/` is gone, the templates are in `characters/templates/`; protocol.md §2.1 and §2.2 say so; no wire change. The TS reader `pregenSheets` the row names went with CON-56. Part 2 (2026-12-15, its own PR): each character's `character.md`, the header (`name`, `name_ru`, `names`, `pronouns`, `look`, `look_ru`; Bren none, with the reason in a comment) above today's card word for word, except Torva's road line in her one card with "On the road," cut, and her `look` world-free ("an old marching song", «старую походную песню»); `worlds/wend/world.json` holds the default table, Torva first as Fair in Wend seated it (the Mill and The Way Back seated Bren first: with the human in Bren's seat the AI order is the same in all three); each pack's `party[]` and `cards/` are gone, the Mill's included: `text_scene::expand` writes the party records from the table and the headers, so every reader reads what it did (the AI player's card, the name matcher, rule N2, Dina's digest), and the Narrator's pack text carries the party's names, pronouns and looks in its own section; the pack check's item 1 (a build, the header's name the build's, a card with every section, the first scene building each seat from that build), with a planted-character test. Still open: the play command naming who sits (the table server's `new` takes no table yet; until it does the world's default seats, and the refusal of a character the first scene lacks comes with it).

todo; design table #617 (decision 0116). Written 2026-12-05 from `docs/design/characters-design.md` §8, after Stas answered its §7 (10:05Z, «по вопросам все Ок идем по рекомендациям»); rewritten the same day for §6 v2 (Stas's three inputs, 10:30Z, and q7 to q9, 10:40Z). Lands only after table #617 merges. Price 33 to 48 USD (was 25 to 35 for v1: plus the builds' move with the server's default directory, `world.json`'s table and the play command's seats); Stas's review 0.75 to 1.0 h (was 0.5 to 0.75: a server path and a protocol line). Open table #614 copies Wend's looks into the Mill's `party[]`; this row replaces those copies with the header whether it merges first or not.

company.md is its own row (MAP-51), not this one: this row is a move a test checks word for word, and git shows each card as a rename; company.md is Zoya's new prose that changes all four AI players' prompts and the Narrator's lore, a different review that only a person can pass, and nothing waits on it while Wend is the only world and the four the only table.
