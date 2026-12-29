---
type: Task
id: API-89
title: "Content lock: twelve trades, and three live scenes"
pri: P1
dest: Ours
size: M
state: done
---

The last four trades open, and the new rules are seen once at a live table.

Done: `content.lock` moved to CHR-29's commit; T7; three all-AI live scenes in the PR body: a Druid who takes a form, a Bard whose die is rolled out of a fight, a Hunter at level 3 with her mark on a foe; Dina's check has no flag of a new rule and the leak scan is clean.

Lowest layer (decision 0080): a live run smaller than a full run; exit rows 4 and 9.

## Status

done 2026-12-27. The lock holds all twelve trades (API-87). The three live scenes were played as two short all-AI games of one bench pack, with a Druid, a Bard and a Hunter at level 3 (Stas, 2026-12-27: «Да, когда стол свободен»). The runs stay on Stas's Mac.

| | Game 1, table 8d2cd64 | Game 2, table bd98078 (#1113) |
|---|---|---|
| Run | `bench_new_trades-2026-12-27T08-47-47-312Z`, 7 min | `bench_new_trades-2026-12-27T09-23-39-740Z`, 11 min |
| Roll audit | 45 of 45 cited | 46 of 46 cited |
| Leak scan | 0 | 0 |
| Dina | 0 flags | 2 flags, both dismissed, neither of a new rule: a miss told as teeth in a coat; "healing in reserve" read as a potion, when the Bard had Healing Word left |
| Druid | took the wolf, was hurt in it, left it by choice | the same; the shape's Temporary Hit Points are in the log and the next hit takes them first |
| Bard | gave the die twice, both spent in the fight | the die given in the fight joined a failed Persuasion check after it, out of the fight: 1d20 (3) + 1d6 (5) - 1 = 7 against DC 13 |
| Hunter | marked, and moved the mark twice | three hits on a marked foe, the mark's die is in the log and every sum adds up |

Found by game 1 and fixed in table #1113: API-112, API-113. Filed: ENG-102, API-114.

Not seen live: Hunter's Lore on the sheet. A player reads the sheet at the start of the turn, before the mark, and each marked foe fell before the Ranger's next turn. It rests on CON-113's tests. The Narrator didn't tell the Bard's die, which joined by itself and changed nothing: the check still failed.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 39, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CON-114, CHR-29.
