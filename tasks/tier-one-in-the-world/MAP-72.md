---
type: Task
id: MAP-72
title: "«Полный пансион» (Full Board): the Lord's Larder"
pri: P1
dest: Ours
size: L
state: done
---

The Larder was in Zoya's homes and in no pack.

Done: the Larder's first scenes with the Guard Captain, the Knight and the Doppelganger who serves a debtor's time. The prisoners' chest comes with MAP-73, the Gelatinous Cube and climbing with MAP-78, Una with MAP-86. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4.

## Status

done 2026-12-26. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 4 and 10 (table #906). Landed 2026-12-26: the pack `full_board` (studio #42: four scenes, seven people, fifteen endings, each with a deed and its reader), `content.lock` on it, and the `waits_on` cells of the Doppelganger, the Guard Captain and the Knight cleared, with the Wererat's from MAP-86 and the Swarm of Rats' from MAP-69, which stand here too. Zoya read it twice and Vera once; both reads are quoted in studio #42. The first all-AI run (2026-12-26, nat20-runs 1c16e01) reached its end in 17 minutes of a planned 95, with the audit, the leak scan and Dina clean; two scenes closed before the company had answered, fixed in studio #46. The second (2026-12-27, nat20-runs f30ad0f, on openings of 80 words, studio #48) waited for the company in both, was as clean, and stopped in the last scene with no ending: a roll call of one name a round used up the 12 rounds an all-AI game may talk with no engine change. Studio #52 shortens it. Left for others: the prisoners' chest (MAP-73), the cube and climbing (MAP-78), why a debtor hangs (MAP-89).
