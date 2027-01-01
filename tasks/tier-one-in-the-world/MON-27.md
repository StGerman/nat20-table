---
type: Task
id: MON-27
title: "Stat blocks for the named casters: people of Wend with three spells of their own (overlay)"
pri: P1
dest: Ours
size: M
state: partial
---

A person record names a stat block and no spells, so a caster is a block (design §2 items 3 and 4).

Done: about 10 overlay blocks under `nat20_demo::` in `content/registries/`, each with up to three spells; the 18 spells of Wave 0 first (MAP-70), then those that shape a scene (MAP-74); Zoya names who casts what. One or two PRs.

Lowest layer (decision 0080): a test with no model (the registry loads, each block casts).

## Status

partial, 2026-12-26. The first six blocks are in `content/registries/monsters/`, for the people pass (MAP-70): `bog_wife` (Mother Sedge), `tooth_puller` (Zeb), `council_surveyor` (Vilma), `clause_debtor` (Paula), `soup_sister` (Pia), `firework_mage` (Niko); Zoya chose who casts what. The coverage check counts a spell a placed block casts. Tests: every listed spell is there to cast, and Hellish Rebuke and Divine Smite are played in a fight.

Left: the second batch, for the scenes of MAP-74. It waits on nothing since 2027-01-01 (New trades is done).
