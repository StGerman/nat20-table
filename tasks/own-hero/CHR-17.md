---
type: Task
id: CHR-17
title: "The goblin as a species from SRD pieces, in our overlay (own hero, design §7 E6)"
pri: P1
dest: Ours
size: M
state: done
area: "4. Characters (E4, E5, E9)"
---

Design §4.7 and §7 E6: `nat20_demo::species.goblin`: Small, Darkvision, Nimble Escape as the Goblin Warrior has it (the Hide half written on the sheet in words and inert, Hide being out). Our own words; Rule 6 puts adventure-only content in this repo's overlay.

Done: the goblin joins exit row 1's test and exit row 10's generated builds. Lowest layer: a test with no model (engine).

## Status

done 2026-12-14. The overlay had to load first: core #158 lets core load overlay folders beside its root (`add_registry_overlay`, `NAT20_REGISTRY_OVERLAYS`; an id defined twice is refused), and the adapter adds `content/registries/` before the registries load. `content/registries/species/goblin.json` is `nat20_demo::species.goblin`: Small, Darkvision 60 ft., the Goblin Warrior's Nimble Escape (Disengage as a Bonus Action; the Hide half words only). It joins `pregens/templates/species.json`, so `hero_templates` builds it with every trade and set of arms and levels it to 3. Exit row 10's generated builds (AGT-183) take it from the same file. Left: the species' words on the sheet and in the book (AGT-182, CON-89).

Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`.
