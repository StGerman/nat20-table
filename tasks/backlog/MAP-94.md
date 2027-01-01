---
type: Task
id: MAP-94
title: "The Mill records the price in the cellar, the purse and what became of the goblin"
pri: P1
dest: Ours
size: S
state: partial
area: "7. Maps and scenario (E7)"
---

*The Silent Mill* asks four moral questions and the world remembers one of them, whether a goblin gave up (`snitt_yielded`). Whether the company paid Gritch or fought him, what it did with the pay, and what became of the goblin who gave up live in the Narrator's `remember`, which lasts one adventure, so no later quest can answer them (Lev's read of 2026-12-30; Stas, 2026-12-31: «Да давай сделам запись выборов»).

The engine writes a deed for a scene's written ending already (API-79), in any scene file. The table gave the Narrator `end_scene`, and the deed index its sources, only for a text scene, and the Mill has none.

Done when each of the three choices writes its deed from the Mill's own scenes, a person of Wendford answers each on a later visit, and no card says something the deed makes false.

Lowest layer (decision 0080): tests with no model for the tool, the rule and the deed index, and `pack load` for the scenes. Then live runs of one scene alone, as MAP-91 had them: the cellar bought, the cellar fought, and the green with a prisoner. That the Narrator picks the right ending of a list, no test without a model can see.

## Status

partial. 2026-12-31: the table's half. A scene file's `endings` give the Narrator `end_scene` and its rule, the deed index reads them, and a scene may give more than one list of ways out, one call each. 2027-01-01: the scenes, the lines Osric and Wenna remember and the two cards' conditions are in nat20-studio (studio #70), and `content.lock` names them. Left: the live runs of one scene alone: the cellar bought, the cellar fought, the green with a prisoner and a purse, and Osric's page on a return to Wendford.
