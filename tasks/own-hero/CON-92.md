---
type: Task
id: CON-92
title: "The made hero is saved and seated: `characters/<id>/`, the party by role, the hero at stop 1 and at Scene 1 (own hero, design §7 E7)"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Design §4.6, §6.2 and §7 E7: the visit's answers and the build write `characters/<id>/` (decision 0116: `build.json`, `character.md`); the party fills by the role the hero leaves (§6.2's table: the companion of the hero's trade is out, the others join at Saltmouth and the Halfway); the hero is seated at stop 1 and, at level 2, at the Mill's Scene 1. Built first on the template's picks (CHR-16), so it does not wait for the clerk.

Done: exit row 3 (for each of the four trades the party at Scene 1 is four, with the other three trades in it). Lowest layer: a test with no model (table).

## Status

partial 2026-12-14. Done, with exit row 3 passing (`crates/nat20-table/tests/made_hero.rs`, no model):
- `nat20_table::made_hero::save` writes a made hero as `characters/<id>/build.json` (a pregen file) and `character.md` (header: name, pronouns, look) in the player's characters folder (`NAT20_CHARACTERS_DIR`, else `$NAT20_HOME/characters`, else `~/.nat20/characters`). The engine finds a build by its `id` among the made heroes' and the companions' (`characters/<character>/build.json`, MAP-47 part 1, table #791, pulled in first on Stas's card of 2026-12-14 22:30Z) alike, and refuses an id two builds share; `save` refuses an id another build has and a header name that is not the build's.
- `party_by_role(trade)` is design §6.2's table, and `cast(trade, hero)` seats the hero in the left companion's seat through the new `load_scene.cast` (contract 1.0.0-dev.87, fixture `cast.jsonl`).

Left:
- The play loop calling it: the visit (CON-90) saves the hero and `play` loads stop 1 and the Mill's Scene 1 with the cast.
- The stops themselves (MAP-58) and the companions met at Saltmouth and the Halfway.
- The human's seat follows the hero's handle, and the names come from the hero's header (MAP-58, CON-89).

Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`.
