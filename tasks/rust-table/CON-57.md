---
type: Task
id: CON-57
title: "B11: the full upstream sync, the last stage of the port"
pri: P2
dest: Fork
size: L
state: todo
area: "1. Engine (core fork)"
---

Done: upstream `main` merged into our fork branch in one `core: Sync upstream` PR (merge commit, Rule 6); for each rule built twice, one implementation kept, never losing an SRD rule we test (the shield's Armor Training check, `shield_without_training_adds_nothing`); the table pin moved to the merge in its own `table:` PR with the adapter ported and the full suite green; `git grep "UPSTREAM(CON-57): " -- ':!tasks'` empty in both repos (the task files name the mark themselves).

## Marked places

Each carries `UPSTREAM(CON-57)` (rule in `TASKS.md`).

- `crates/nat20-api-server/src/adapter/conditions.rs`, `events.rs`, `sheet.rs`, `game.rs`: a creature's name read from `EntityIdentifier`. Upstream 90ab64f drops the name from it; names come from `EngineState::entity_name` and an `EntityCensus` that keeps despawned creatures' names.
- `crates/nat20-api-server/src/adapter/game/level_up.rs`: we award XP when the table says a fight is won. Upstream 2bea6ab awards it itself when a monster is defeated (`experience::award_for_defeat`, `ExperienceDistribution` in the registry rules): keeping both pays twice.
- `crates/nat20-api-server/src/adapter/monster.rs`: our stat-block registry and `systems::monsters::spawn`. Upstream 6487f7a has its own monster registry (`MonsterDefinition`, `EntityTemplate`, fractional CR) with the same Goblin Warrior and Goblin Boss ids.
- In the fork (core #94): `core/src/systems/experience.rs` (XP, upstream 2bea6ab and fb1a2d7), `core/src/systems/monsters.rs` (monster registry, upstream 6487f7a, 572d6df, 5c3be99, 4d9ea61), `ArmorType::Shield` in `armor.rs` (upstream a8bb172, no Armor Training check).

## Status

todo. Written 2026-12-10 on Stas's word in the thread "Sync upstream nat20 changes into fork demo": the full sync is the port's last stage, and code the sync will touch is marked from now on.

Upstream `main` on 2026-12-10 was 9627e3a, 14 commits after the shields (a8bb172), 126 files, +4,673 and -1,361 lines. A trial merge into `demo` gave 30 conflicts, 11 of them add/add on the same files: monster registry and goblin stat blocks, XP (ours is ENG-31), the shield, Nimble Escape, schemas. Two upstream bug fixes come with it: concentration that outlived a despawned caster (01ced5d), and effects tied to a despawned creature's turn that never ran out (9627e3a); neither cherry-picks onto `demo` alone. Waiting makes the merge bigger, not riskier per line, because upstream keeps building systems we already have; whether to stop taking upstream wholesale is a question for after the cutover. Price: a guess, 2 to 3 thread-days and 2 PRs for Stas.
