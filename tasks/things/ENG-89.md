---
type: Task
id: ENG-89
title: "Attunement: at most three, at a Short Rest, ended by a rest the item is not carried through or by choice"
pri: P1
dest: Fork
size: M
state: done
area: "2. Items"
---

Core has no attunement; 21 of the 56 SRD items that land here need it (scope §3 item 4).

Done (design PR 6, rules At1 to At5 and W1; decision 0154 C): a creature's attuned items are a set on the creature, at most three; attuning takes a Short Rest that names the item; it ends at a rest the item is not carried through, at death or by choice; an attuned item's magic works only for its attuned holder; a magic item core has no slot for works while carried. First items: Cloak of Protection, Stone of Good Luck. Lowest layer: a test with no model (core).

## Status

done 2026-12-24, core #194. `item.attunement` is `any`, `spellcaster` or a list of classes. The `Attunements` component is saved with the creature. `systems::attunement::attune` and `end_by_choice` are the end of a Short Rest the caller makes: one attunement per rest is the table's rule (API-94). An attunement ends at death and at the end of a rest without the item. A magic item with no slot is `kind: carried` and works while carried. A caller that moves things with world-only calls (`give_item`, `add_item`) calls `sync_carried` after, which the table owes in API-94. Event `AttunementChanged`. First items: Cloak of Protection, Stone of Good Luck. Pinned by the Things pin bump after ENG-91's first part.
