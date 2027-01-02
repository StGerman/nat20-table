---
type: Task
id: MAP-84
title: "«От заката» (From Dusk): the caravanserai"
pri: P1
dest: Ours
size: L
state: todo
---

The caravanserai has no quest.

Done: the devil notary with his Imp and his Nightmare, the lamia's show, the Brass wyrmling, the troll's hand, the far trader's stock, and the Suggestion caster at a signing, which is no fight, so he never compels the party (C2). Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4.

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 10 (table #906). Waits on: DAT-14, API-98, ENG-64, MAP-73, AGT-199, and Summons (`tasks/summons/`): MON-32 the Imp and ITM-22 the troll's hand, both at the table with API-140. The Nightmare and the wyrmling fly, which design §13 does not list for this quest: Wings too. Waits on MAP-87 too: the quest opens at `caravanserai` (decision 0163). The shape, one night keeping the carters' key with the other guests in `stands` variants (scope, round 6), was asked of Stas and not answered; the writer and Zoya settle it.

2026-12-26 (MAP-70, MAP-73): Gaspar the notary, Benno and Selma with her stock live at `caravanserai` in `worlds/wend/npcs.json` already, with no scene there: this quest is where a party first meets them. It also owes Paula's clause (she signed with Gaspar unread; the candle is his) and the pledge Zeyna holds.

2026-12-30 (Stas's words, `milestone.md`): one night inside one house is what he said wearies him. The writer and Zoya find what takes the party out of the yard and back before dawn.

2027-01-01: `caravanserai` gets its ground as a model at once, no painted plan (Stas; MAP-104).

2027-01-02, from the Summons design (§8, §18): a town does not react to Gaspar's Imp; who saw it does, and only if a scene writes the deed, which this quest owes. A death of the Imp as a person a scene placed writes `killed_<npc>` (rule C6).
