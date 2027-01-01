---
type: Task
id: MON-27
title: "Stat blocks for the named casters: people of Wend with three spells of their own (overlay)"
pri: P1
dest: Ours
size: M
state: done
---

A person record names a stat block and no spells, so a caster is a block (design §2 items 3 and 4).

Done: about 10 overlay blocks under `nat20_demo::` in `content/registries/`, each with up to three spells; the 18 spells of Wave 0 first (MAP-70), then those that shape a scene (MAP-74); Zoya names who casts what. One or two PRs.

Lowest layer (decision 0080): a test with no model (the registry loads, each block casts).

## Status

done, 2027-01-01. Eight blocks in `content/registries/monsters/`. The first six came with the people pass (MAP-70, 2026-12-26): `bog_wife` (Mother Sedge), `tooth_puller` (Zeb), `council_surveyor` (Vilma), `clause_debtor` (Paula), `soup_sister` (Pia), `firework_mage` (Niko). The second batch is for MAP-74: `sheep_counter` (Gwyn: Sleep) and `coat_minder` (Magda: Charm Person, Silent Image, Invisibility). Zoya chose who casts what. The coverage check counts a spell a placed block casts. Tests: every listed spell is there to cast, and Hellish Rebuke and Divine Smite are played in a fight.

Eight and not about ten: of the spells that need a caster, only these four were left to MAP-74. The others wait on a wave or a quest of their own (`waits_on` in `crates/nat20-devkit/data/tier-one.csv`: MAP-75, MAP-77, MAP-78, MAP-82, MAP-84), and each brings the blocks its casters need in its own table PR.
