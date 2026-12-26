---
type: Task
id: MAP-87
title: "Nine new places in Wend, one for each tier 1 quest"
pri: P1
dest: Ours
size: M
state: todo
---

The map has one free slot, and it is «Камень A»'s; none of the nine quests can open.

Done: the nine places of scope §2.3 in `worlds/wend/map.json` with their roads, sights and lore lines, the lighter across the firth with a scene zone of its own, so no wagon scene is drawn at sea, and the drawing brought in line (the summer huts nearer the farms, the relief's old compass labels). The six on the coast are found once the party has stood in Saltmouth; Bald Hill is undiscovered until the Godmother. Every place keeps its id where a pack already uses one (`cork_outer_quay`, `bald_hill`). Zoya's board check and Vera's read of the names and sights are quoted in the studio PR. It closes when table main's `content.lock` holds it.

Lowest layer (decision 0080): a test with no model (`pack load`) and a person (Zoya, Vera).

## Status

todo. Filed 2026-12-25 from decision 0163. Places without a pack are placed before their quests, so check first what the travel choice shows for a place with nothing to open.
