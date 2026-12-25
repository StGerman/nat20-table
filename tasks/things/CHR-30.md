---
type: Task
id: CHR-30
title: "The made hero's pack by the book, and the Mill and road sentences it needs (nat20-studio)"
pri: P1
dest: Ours
size: S
state: partial
area: "4. Characters (E4, E5, E9)"
---

The class templates name only the lights of their packs (`characters/templates/*.json`).

Done (design PR 17 as amended, Stas 2026-12-24: «Рюкзак целиком по SRD»): a nat20-studio PR names each template's SRD equipment pack and each background's gear; Scenes 4 and 6 of the Mill name a rope or Manacles of the hero's own beside Snitt's rope; the road's cards say whose rations they spend; then `content.lock` moved here. Zoya reads the scene sentences. Lowest layer: the `hero_templates` test; a person (Zoya).

## Status

partial, 2026-12-25. The table reads a background's gear and coin (`Background::equipment`, `gold`) and `with_background` swaps them, so a hero on another background gets that background's things and not the template's; the Russian seat names every thing in the packs. A file without gear still loads. Lowest layer: `template::tests`. Left: the nat20-studio PR with the packs, the gear and the Mill's and road's sentences, then `content.lock` here with the `hero_templates` check that each template holds its pack.

Two readings of the SRD (5.2.1, Classes): the Fighter's pack is the Dungeoneer's, not the Explorer's the template named; the arms stay the template's own sets (own-hero design §4.9), and what else the class starts with (a Holy Symbol, a Spellbook, a Robe) comes with the pack.
