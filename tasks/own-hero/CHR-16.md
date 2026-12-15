---
type: Task
id: CHR-16
title: "Four class templates at level 1: default picks, arms sets, and `recommended` picks for levels 2 and 3 (own hero, design §7 E2)"
pri: P1
dest: Ours
size: S
state: done
area: "4. Characters (E4, E5, E9)"
---

Design §4.9 and §7 E2: one template per trade (Fighter, Barbarian, Cleric, Wizard) holding the default for every pick SRD 5.2.1 leaves open at level 1, the short list of arms and armour sets each trade can start with (every item SRD and in core), the class pack with its light (§5: 10 Torches and Oil for Fighter and Barbarian, a Lamp for Cleric and Wizard, as core #108 put them in the packs), and the `recommended` picks for levels 2 and 3. The four pregens carry the same packs' lights. The PR names the file's place.

Done: exit row 1, for the ten species of the first build (the nine of SRD 5.2.1 in core and the goblin, CHR-17): every template builds at level 1 with every species and levels to 3 on `recommended` alone. Lowest layer: a test with no model (engine).

## Status

done 2026-12-14. Templates in `pregens/templates/` (`fighter`, `barbarian`, `cleric`, `wizard`, and `species.json` shared by all), composed by `nat20_api_server::template::compose`. Defaults: Standard Array with the trade's ability first; Fighter and Barbarian Soldiers, Cleric an Acolyte (Magic Initiate (Cleric): Thaumaturgy, Mending, Command), Wizard a Sage (Magic Initiate (Wizard): Mending, Prestidigitation, False Life); arms sets: Fighter sword and shield, greatsword, bow; Barbarian greataxe, greatsword, spear and shield; Cleric mace and shield in chain mail or a chain shirt, spear; Wizard quarterstaff, dagger. The test `hero_templates` builds each trade with each of the nine SRD species and each set of arms, and levels each to 3 on its `recommended` picks, failing when a level-up falls back to the first options. The four pregens carry their packs' lights. Left: the goblin joins `species.json` with CHR-17; core's Wizard skill list lacks Nature (the template picks Investigation and Medicine).

Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`.
