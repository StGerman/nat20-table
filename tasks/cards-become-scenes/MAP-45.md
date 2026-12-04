---
type: Task
id: MAP-45
title: "Text scenes: the scenes/<id>.md reader, the bare scene from the place record, the guard, and the Narrator's tools to stand a scene"
pri: P1
dest: Ours
size: L
state: done
area: "7. Maps and scenario (E7)"
---

Text scenes design §3, §5 item 2 and §8, PR 2 (decision 0115). Today a scene is hand-written JSON (14 files, 1,621 lines) and the Mill's Narrator has neither `place_creature` nor `start_fight`.

Done means:
- The game reads `scenes/<id>.md`: a header (`place`, `title`, `here`, `later`, `on_end`, `checks`, and for a drawn scene `draw` and `decision` in today's types), then the prose with "Who is here". The skeleton's scene entry shrinks to the id in the pack's order.
- `pack:places` generates the bare scene of each place (anchors and the way in); the table loads it. No scene file is written by hand.
- The guard of design §3.3 step 4: the table refuses the opening narration while a person of `here` does not stand in the scene and is not dead.
- The Narrator's tools: `place_creature` with a person (`npc`), `start_fight` with its terms (`surprised`, `surrender`, `end_reasons`; `on_end` added by the table from the header, never by the Narrator), and `becomes{handle, person}` for a `later` person; decision 0114's `dress` follows the placement unchanged.
- The Narrator's prompt lines: stand who the text says before the opening, in one response; name a side surprised only on a check the engine rolled (§3.4).
- `pack:check` of design §5 item 2: the header's schema; every backticked id a real creature-list entry, anchor of its place, person, scene, flag or deed; every header deed read somewhere.

Check: design §6 row 1, `pack:check` accepts the text yard and fails on a planted scene for each check of §5 item 2: test, no model.

Waits on: API-65.

## Status

Done in the PR that carries this row (stacked on table #603). `game/src/pack/text-scene.ts` reads the header and fills the skeleton entry in from it; `pack:places` writes the bare scene; `text-scene-check.ts` holds `pack:check`'s three rules; the tools, the guard and the prompt lines are in `game/src/table/tools.ts` and `game/src/agents/dm.ts`, offered only to a pack that has a text scene. Tests: `game/test/text-scene.test.ts`, on a copy of the Mill with its yard as text.

Settled on the way, in design §3.2 and `scenarios/README.md`:
- The header also takes `title_ru`, `beat`, `target_minutes`, `rest` and `enter` (all optional); exits are sentences with the next scene's id in backticks.
- A dead person of `here` passes the guard once the engine has refused to place them (`person_dead`): the Narrator tries, the table remembers.
- `draw` and `decision` are accepted by the header and read by nothing until MAP-41.
- A person of `here` stands under their own id as the handle, whatever handle the Narrator gives (the seat's person card and the world find a person by it); one who stands there already counts for the guard and is not placed twice; who a creature came to be is kept when it is carried into the next scene (Copilot on table #604).
- Left open, for MAP-46's proof to read: after `becomes` the seat calls the goblin by the person's name, but the person's card and face do not follow, since the seat finds a person by handle and a creature's handle cannot change.
- The header is YAML: the game gains the `yaml` package (2.9.1, ISC, no dependencies of its own).

Left for the rows that convert a real scene (MAP-46 on a copy, MAP-42 for the Mill): `crates/nat20-api-server/tests/deeds.rs` reads written deeds from scene files only, so a pack whose only writer of a deed is a text header fails "every deed a card reads is written" until that test reads headers too; `game/src/play/deeds.ts` already does.

Written 2026-12-04 from `docs/design/text-scenes-design.md` §8 (table #599, decision 0115), after Stas answered its §9 questions (2026-12-04 22:46Z). Price 38 to 48 USD (reader, generator, guard, three tools and prompt lines: above MAP-42's 30 to 32); Stas's review 0.75 to 1.0 h (prompt lines included). Lands only after table #599 merges.
