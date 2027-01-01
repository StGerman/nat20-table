---
type: Milestone
title: "Own hero and prologue"
description: "The human makes their own hero in the clerk's arrivals book and plays a short prologue before The Silent Mill, level 1 to 2, with level 3 at the Mill's end (design `docs/design/creation-and-prologue-design.md`, decisions 0119 and 0121); a v1.0 need; no number until Stas gives one"
state: open
---

# Goal

Design `docs/design/creation-and-prologue-design.md` §1: the player makes their own hero in a visit to a clerk who writes them into a book; the first hour teaches the game without a tutorial screen; a short prologue before *The Silent Mill* takes the hero from level 1 to level 2 and gathers the company, and the Mill's end brings level 3. Decisions 0119 (the hero and the prologue) and 0121 (the clerk builds the hero after the book closes), both Accepted by Stas on 2026-12-14 21:18Z; the design and 0119 merged in table #648, 0121 in table #662, both on 2026-12-10.

Stas's priority 1 for v1.0 (2026-12-11 18:18Z, as `docs/roadmap.md` "Order now" quotes it).

# Exit criterion

`docs/scope/your-own-hero-scope.md` §4 (Proposed, written 2026-12-14): design §7.1's eleven rows, each with its lowest layer (decision 0080) and the row that carries it. Row 8 is the exit pair (0043): the all-AI half first, Stas's half only after it passed, on one build. Rows 1 and 10 count ten species at the pair and thirteen when CHR-18 lands, with no new pair.

# Tasks

Order: scope §8 "Plan". Every PR waits for one Copilot round, answered, before auto-merge (Stas, 2026-12-14 21:01Z).

- Core half, done and pinned (table #730 and later pins): CHR-13 (E3), CHR-14 (E4), CHR-15 (E5), ENG-54 (E11, core PR), ENG-55 (the narrated-spell shell).
- Lane A, contract: API-79 (E1, story XP), API-80 (E11, table PR: a scene's light).
- Lane B, data: CHR-16 (E2, the four templates), CHR-17 (E6, the goblin).
- Lane C, table and app: CON-92 (E7), CON-90 (E17, table half), AGT-183 (E18), CON-89 (E15), CON-88 (E8, app); CON-58, then CON-59 (app), the bag and the sheet's things.
- Lane D, content with Zoya and Vera: MAP-57 (the bible's A1, A2 and Zoya's two), AGT-182 (E17, the clerk's lines and prompt), MAP-59, MAP-58, MAP-60 (E9 in three), MAP-61 (E10), MAP-62 (E12); after MAP-58, MAP-95 (the clerk's lines on the new trades), not in the exit pair's build.
- Lane E, the prologue's party and the hand-off (`docs/design/prologue-party-and-handoff-design.md` §8, decision 0169): API-120, CON-153, CON-154, CON-155, one after another; beside them API-121, then API-122, each merged after the contract PR before it. In lane D, MAP-92 after CON-153, MAP-58 after CON-154, then MAP-93, then MAP-60. In lane C, CON-156 (app) after CON-155, and CON-92's last part before MAP-58's live run. All of them are in the exit pair's build, API-122 included (Stas, card, 2026-12-28).
- Second build, after the exit pair: CHR-18 (E13), MAP-63 (E14).
- After Water: CHR-32, the fish-folk as a playable species (Stas, 2026-12-24 18:02Z, on `docs/design/tier-one-in-the-world-design.md` §16 item 5).
- Out of the milestone: CON-91 (E16, the drawn face), in `tasks/backlog/`, P2.

# Status

open, no number. Folder made 2026-12-12 with the core half's rows, on Stas's answer in the thread "Plan the road to v1.0", 08:21Z: «Ok for all recommendation» (ask 1: write the tasks for the hero's core half). Those five rows are done (core #105 to #109, pinned).

2026-12-14: Stas's go to build the milestone, 21:01Z: «Запускай "Свой герой" и пролог до 3-го уровня, вместе с сумкой и листом героя (CON-58/59) - но пожалуйста жди ревью от Copilot минимум 1 прогон». On it Yan wrote the scope draft `docs/scope/your-own-hero-scope.md` (design §2 and §9 owe it before rows), the eighteen rows for the rest of design §7 (E1, E2, E6 to E10, E12 to E15, E17, E18, and E11's table PR; E9 in three content rows, E17 in a content half and a table half, and MAP-57 for the bible rules design §4.7 owes), CON-91 for E16 in the backlog, and moved CON-58 and CON-59 here from the backlog. The rows reach main only in the scope's PR, on Stas's `/lgtm`. At 21:18Z Stas accepted decisions 0119 and 0121 and the design on a card ("Yes, start code now"), so code starts on the rows beside the scope's `/lgtm`. The table is Rust since CON-55 (`game/` removed by table #726), so no row waits on the cutover.

Price (scope §8): 21 PRs, thread work 35 to 65 h in four lanes, Stas 6 to 6.5 h (3 to 3.5 h of it his half of the pair), 6 to 10 calendar days from the scope's merge to the pair. The prologue's party adds nine rows and makes MAP-58 larger (Yan, 2026-12-30): 11 PRs more, 20 to 37 h of thread work with MAP-58 at the same hours a PR, and 1 to 2 h of Stas.

Not in any row: the Dragonborn ancestries core lacks, Invisible, and the Goliath's giant ancestries beyond Hill (CHR-13 landed Hill only); see `docs/roadmap.md`, "SRD tier 1".
