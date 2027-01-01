---
type: Task
id: CON-92
title: "The made hero is saved and seated: `characters/<id>/`, the party by role, the hero at stop 1 and at Scene 1 (own hero, design §7 E7)"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Design §4.6, §6.2 and §7 E7: the visit's answers and the build write `characters/<id>/` (decision 0116: `build.json`, `character.md`); the party fills by the role the hero leaves (§6.2's table: the companion of the hero's trade is out, the others join at Saltmouth and the Halfway); the hero is seated at stop 1 and, at level 2, at the Mill's Scene 1. Built first on the template's picks (CHR-16), so it does not wait for the clerk.

Done: exit row 3 (for each of the four trades the party at Scene 1 is four, with the other three trades in it). Lowest layer: a test with no model (table).

## Status

done 2027-01-01 (partial from 2026-12-14). Done first, with exit row 3 passing (`crates/nat20-table/tests/made_hero.rs`, no model):
- `nat20_table::made_hero::save` writes a made hero as `characters/<id>/build.json` (a pregen file) and `character.md` (header: name, pronouns, look) in the player's characters folder (`NAT20_CHARACTERS_DIR`, else `$NAT20_HOME/characters`, else `~/.nat20/characters`). The engine finds a build by its `id` among the made heroes' and the companions' (`characters/<character>/build.json`, MAP-47 part 1, table #791, pulled in first on Stas's card of 2026-12-14 22:30Z) alike, and refuses an id two builds share; `save` refuses an id another build has and a header name that is not the build's.
- `party_by_role(trade)` is design §6.2's table, and `cast(trade, hero)` seats the hero in the left companion's seat through the new `load_scene.cast` (contract 1.0.0-dev.87, fixture `cast.jsonl`).

Done 2026-12-17, the save after the book (`crates/nat20-table/tests/made_hero_saved.rs`, no model):
- `made_hero::save_made` takes a closed book's `Made`: the clerk's picks fitted and checked (AGT-183), taken to level 2 on the template's level-2 recommendations (`template::at_level_two`; a pick the clerk already gave is swapped for the first unused one on the open list), saved with the header (name, pronouns from he/she/they, the entry as `look`). The id is the name in plain Latin letters (a Russian name spelled out), `hero` when nothing is left, `_2`, `_3`, … when taken.
- A model table of `nat20 new --arrivals` saves the hero when the book closes and prints its id and folder; the book's own clerk (`clerk: book`, the fixtures) saves nothing.

Done 2026-12-18, the saved hero plays (`crates/nat20-table/tests/hero_at_the_mill.rs`, no model): `nat20 new <adventure> --hero <id>` (admin `TableSource::Adventure.hero`, protocol §10) seats the hero at the phone's seat in the seat of the companion who shares the hero's trade in the world's default table; the Narrator's party text and the seat's names read the hero's header (name, look); the DM's tools send `load_scene.cast` with every load that does not carry that seat, so the engine builds it from the hero's build. A hero is found in the player's characters folder as well as the companions'. The arrivals table prints the command when it saves the hero.

Done 2027-01-01, the hero at an all-AI table (`crates/nat20-table/tests/hero_in_a_company_seated_by_role.rs`, `table_loop/hand_off_tests.rs`, no model), which closes the row:
- `nat20 new <adventure> --hero <id> --seat ai` and `nat20-dev play <adventure> --hero <id>` seat the hero at an AI player's seat (`live::HeroAt::AiSeat`; admin `TableSource::Adventure.hero` with `seat: ai`, protocol §10, which was refused until now). The player's card is the card below the header of the hero's `character.md`, or the book's entry when the file holds the header alone, as the book saves it; its class is the hero's trade.
- The table calls on that player by the hero's own names, never by the seat's handle: in a pack seated by role the handle is the name of the one who left, and a line about her calls on nobody.
- The hero's own party, the hand-off to the adventure that follows and a dead hero's refusal go by the hero's seat (`Cast::hero_seat`, `DmTools::hero_seat`), whoever plays it: rule H3's check that the hero lived (`DmTools::goes_on`) reads that seat at a table nobody sits at. A level the hero is owed is taken on the recommended picks before the next adventure's first scene opens, since no turn is the player's before it.
- `nat20-dev clerk --save` keeps the hero its visit made, so a play with no person has a hero to seat (scope gap 2: a fixed entry). `nat20-dev play` follows, checks and moves every run folder of a game that went on to the adventure that follows, oldest first.

Not checked here: a live game. MAP-58's run of the prologue's scenes 2 to 4 is the first.

Moved to their own rows on 2026-12-30: the companions met at Saltmouth and the Halfway (CON-154), the hero in a saved party (CON-155), the scenes themselves (MAP-58).

Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`.
