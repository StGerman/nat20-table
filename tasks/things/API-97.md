---
type: Task
id: API-97
title: "Draw or stow one weapon as part of each attack"
pri: P2
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

SRD 5.2.1 lets a creature equip or unequip one weapon with each attack of the Attack action, beside the turn's one free object interaction. `equip` (API-90) knows only the free interaction, so a character who picks a fallen sword up off the ground this turn has spent it and can't take the sword in hand until the next.

Done: a second weapon change is served on a turn whose attack pays for it, before or after the attack, once per attack; the fixture shows a sword picked up, drawn and swung in one turn. Lowest layer: fixture replay, no model.

## Status

done 2026-12-25: core `systems::weapon_change` (core #242), contract 1.0.0-dev.95, protocol §4.20, fixture `weapon_with_attack.jsonl`. A weapon drawn before the attack holds the Action for that attack; a swap of two weapons still takes the object interaction. A monster keeps the object interaction alone. Found 2026-12-25 while building API-90.
