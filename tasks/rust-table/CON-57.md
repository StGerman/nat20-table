---
type: Task
id: CON-57
title: "B11: the full upstream sync, the last stage of the port"
pri: P2
dest: Fork
size: L
state: done
area: "1. Engine (core fork)"
---

Done: upstream `main` merged into our fork branch in one `core: Sync upstream` PR (merge commit, Rule 6); for each rule built twice, one implementation kept, never losing an SRD rule we test (the shield's Armor Training check, `shield_without_training_adds_nothing`); the table pin moved to the merge in its own `table:` PR with the adapter ported and the full suite green; `git grep "UPSTREAM(CON-57): " -- ':!tasks'` empty in both repos (the task files name the mark themselves).

## Status

done 2026-12-11, pulled ahead of CON-56 on Stas's word ("before any core work in the fork, update it to fresh nat20"). Core #97 merges fork `upstream` (9627e3a) into `master`; table: the pin moves to its head, the adapter ported, the marks gone.

What the sync kept, where both sides had built the same thing:

- Monsters: one registry in our stat-block format, with upstream's Goblin Minion, Goblin Tank and Training Dummy ported into it, and its `actions` and `brain` fields. Goblin Boss gets upstream's Redirect Attack. Monsters spawn through `entities::common::spawn_bundle` and equip from their inventory.
- XP: upstream's `award_for_defeat` and level table, with our worth and award helpers kept. The table's monsters carry `ExperienceAwarded`, so a fight is still paid once, by the table. Pregens start with the XP of their level.
- Shield: upstream's own item type, with our Armor Training check kept.
- Rests: ours (a creature at 0 HP takes no long rest, SRD 5.2.1).

What changed for the table: `item.chainmail` is now `item.chain_mail` ("Chain mail"; a roster saved with the old id still loads); a creature already in reach steps 0 ft, not 0.4 ft, because line of sight that is ignored is no longer raycast; the dice of the scripted yard and Mill fixtures moved, so four reaction tests and the all-AI Mill test play new seeds. Core #97 also fixes a move upstream refused when a creature in reach stood in another's space.
