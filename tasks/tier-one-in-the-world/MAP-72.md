---
type: Task
id: MAP-72
title: "«Полный пансион» (Full Board): the Lord's Larder"
pri: P1
dest: Ours
size: L
state: todo
---

The Larder is in Zoya's homes and in no pack.

Done: the Larder's first scenes with the Guard Captain, the Knight and the Doppelganger who serves a debtor's time. The prisoners' chest comes with MAP-73, the Gelatinous Cube and climbing with MAP-78, Una with MAP-86. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4.

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 4 and 10 (table #906). Waits on: DAT-14, API-98. Waits on MAP-87 too: the quest opens at `lords_larder` (decision 0163).
