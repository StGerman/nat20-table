---
type: Task
id: API-94
title: "An item's state on the wire: attunement, charges, the rolls, destruction, the roster"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done (design PR 20, rules T2, T3, T7, T8, Rule 1): attuning (held pending on the creature and applied at the next rest the scene offers, Zoya), `ItemLine.attunement` and `charges` on the owner's and the DM's sheet only (Rule 3, the visibility scan), the dawn and last-charge rolls, `item_destroyed`; the roster saves attunements and spent charges and a new session restores them. Lowest layer: fixture replay, the visibility scan.

## Status

done 2026-12-25 (contract 1.0.0-dev.94, protocol §4.21, fixtures `attunement.jsonl` and `item_charges.jsonl`). The wish is its own command, `attune{actor, item, end?}`, held on the creature until its next Short Rest, in place of the design's `short_rest.attune` field (§8 of `docs/design/things-design.md`): the design's own rule is that it is asked for before the rest. A night does not grant it: the SRD names a Short Rest. The Narrator has the `attune` tool. A dawn passes at the end of `rest_night` and for the days before a roster's next contract or site; loading a roster mid-contract passes none (T8). `systems::attunement::sync_carried` runs after an outfit, a gift, a theft and a loot.

Left for the lines and the bag (CON-116, CON-117): the thing's row says when one charge is left that the last one may destroy it. Vera, reading the crumble line, asked to be told before she fires. Written 2026-12-24 from `docs/design/things-design.md` §14 and Stas's answers in the Things thread (table #904).
