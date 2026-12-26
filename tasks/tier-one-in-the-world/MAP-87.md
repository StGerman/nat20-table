---
type: Task
id: MAP-87
title: "Nine new places in Wend, one for each tier 1 quest"
pri: P1
dest: Ours
size: M
state: done
---

The map has one free slot, and it is «Камень A»'s; none of the nine quests can open.

Done: the nine places of scope §2.3 in `worlds/wend/map.json` with their roads, sights and lore lines, the lighter across the firth with a scene zone of its own, so no wagon scene is drawn at sea. The six on the coast are found once the party has stood in Saltmouth; Bald Hill is undiscovered until the Godmother. Every place keeps its id where a pack already uses one (`cork_outer_quay`, `bald_hill`). Zoya's board check and Vera's read of the names and sights are quoted in the studio PR. It closes when table main's `content.lock` holds it.

Lowest layer (decision 0080): a test with no model (`pack load`) and a person (Zoya, Vera).

## Status

done 2026-12-26: nat20-studio #28 (Zoya's and Vera's reads are quoted there), merged by Stas, and the table PR that moves `content.lock` to it. Filed 2026-12-25 from decision 0163.

Left out, and where it goes:

- The drawn map shows none of the nine: its picture is baked from its own layout. That is MAP-88.
- "The six on the coast are found once the party has stood in Saltmouth" is not in the map: a place is discovered by arriving, by the map's own mark or by opening a session there, and nothing else. All nine are undiscovered, and each quest's opening carries its condition.
- Until the quests exist, a text map lists three "unknown road" lines at Saltmouth and two at the Highsteads.
