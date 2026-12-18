---
type: Task
id: CON-90
title: "The visit at the table: the seven-field form, «Sign.» only when filled, offered answers, the reading and one strike (own hero, design §7 E17, the table half)"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Design §4.1 to §4.5 and §7 E17's table half: the form of seven fields and the check that each is filled before "Sign." is offered, whatever the order; the clerk's turn on the model with his written lines (AGT-182) and his leave; the offered answers after every "but" and after every answer he gives for the hero; the reading in two parts; the one strike; the events the seat sends to the book page (seat contract under Rule 1, fixtures, `xtask gen`).

Done: exit row 4 (every written answer has its line in both languages and both genders; "Sign." never offered while a field is empty) at its lowest layer, a test with no model (table data and the form check); exit row 7 (on own words the model's clerk keeps his voice rules) at a live run smaller than the exit run (the visit alone, a fixed set of answers).

## Status

partial (2026-12-17). PR 1, the table's side with no model: `crates/nat20-table/src/arrivals.rs` reads `arrivals/lines.json` and runs a visit (the seven fields; what his turn may ask, his leave to change the order and his own two questions; the offers after every question and every "but"; the name's pronoun joke and the way to correct him; the description with the species word and the carried line by code; the reading in two parts; one strike; the entry for `look`), and `tests/arrivals_visit.rs` holds exit row 4's form half: "Sign." never offered with a field empty, in all 5,040 orders and both languages; a struck observation absent from the entry; own words cannot change the species word or the carried line. PR 2, the book page on the seat wire (Stas picked the seat writing its words, 2026-12-17): `source.kind: arrivals`, the `book` event and ask, the clerk's lines as `narration`, the answers as `options`, a no-model clerk (`ByTheBook`), and the seat fixture `contract/seat/arrivals.jsonl` of one whole visit. PR 3, the model's clerk: `agents/clerk.rs` plays his turn on the model with `prompts/clerk.md` (now in `PromptName`, read whole) through three tools, `choose` (what he asks next, from his list), `say` (his line on own words and which way it cut) and `describe` (the description's two lines); a line with a word his voice never uses, or too long, is refused and said again; a turn that fails or picks a move off his list falls back to `ByTheBook`, so the book always closes (`tests/arrivals_clerk.rs`, a scripted model). Exit row 7's live run is `nat20-dev clerk [--language ru]`: one visit with a fixed set of answers (own words after a "but", for the past, for the one thing, an objection, a dictated description), printed for a person to read. Left for PR 4: the table seats the model's clerk on the phone (the server's arrivals table calls through the relay), and Stas's read of exit row 7's run. That run was played on his Mac on 2026-12-17 at 4f98b4cc, English and Russian, with no turn falling back and no word his voice never uses (the transcripts are in the PR, not in the repo). Was todo. Lane C, after AGT-182 (the lines and the prompt) and CON-92. CON-88 and CON-89 wait on it. Critical path. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.
