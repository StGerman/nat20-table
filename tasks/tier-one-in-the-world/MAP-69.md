---
type: Task
id: MAP-69
title: "Wave 0: the zone sets, drawn scenes for the lowland, the slopes, the Highsteads and the coast"
pri: P1
dest: Ours
size: L
state: todo
---

Of core's 131 tier 1 monsters 9 stand anywhere in Wend.

Done: about 23 drawn scenes by the looser count (design §4.4), at about 5 a studio PR: Zoya's homes for the beasts and humanoids in core, the first scenes the coast has. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4.

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 4 (table #906). Waits on: DAT-14, API-98; MAP-41 to write them (new cards are blocked until MAP-42, new scenes are not from MAP-41 on); MAP-42, ENG-52 and AGT-164 before a party can draw one, and only then do they count. The Swarm of Rats already stands in `full_board` (MAP-72), so its `waits_on` is cleared; a drawn scene may still use it.
