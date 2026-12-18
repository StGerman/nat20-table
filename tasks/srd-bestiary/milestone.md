---
type: Milestone
title: "SRD bestiary («Бестиарий SRD»)"
description: "The SRD 5.2.1 monsters up to CR 4 that need no rule beyond this box and the earlier ones, with the conditions they lay and swarms: the SRD road (KR B4) and the SRD tier 1 slice for monsters (KR B9); no number until Stas gives one"
state: done
---

# Goal

The SRD road (KR B4): the monsters of CR 0 to 4 come into core (Rule 6) through a content factory with auto-approval, beside the other milestones. Count of 2026-12-11 (<https://claude.ai/artifact/2wPSW5KQkWmdSDGCZH9jc5>): 206 monsters missing.

- **88 data:** stat blocks only. Senses, speeds other than walking and condition immunities are dropped with a note until their rule exists.
- **The rules here:** Grappled, Charmed, Frightened, Unconscious, Petrified, Deafened, condition immunity, and swarms. With them 24 more monsters land, and 6 spells, 6 magic items and 2 class features in other boxes.
- **With other boxes:** 15 monsters with the Godmother (Restrained, Recharge, monster spellcasting; Restrained is ENG-53 since 2026-12-12 and the count is not redone), 54 with Wings, 11 with water, 4 with New trades (shape change), 1 with Summons, 9 with the long tail (ooze split, item damage, incorporeal, ethereal, engulf).
- **Waits on** Restrained (ENG-53), done 2026-12-12 (core #103, pinned in table #723); no other rule. Scope and design merged 2026-12-12 (table #722).
- **Corrected by Stas's answers (2026-12-12):** Recharge moved here (12 more monsters), Unconscious and Deafened to New trades, Petrified and the Basilisk held. The box accounts for 120: 119 to land, 1 held. The lists above are the count of 2026-12-11 and stay as history.

# Exit criterion

From `docs/design/srd-bestiary-design.md` §14 (table #722, merged 2026-12-12 on Stas's `/lgtm` 18:01Z; scope `docs/scope/srd-bestiary-scope.md`, decision 0132; each page's "Stas's answers (2026-12-12)" wins over its body). Six rows; none needs a model, a run or Stas. The box is stock: no scene places a new monster at this exit.

1. Every rule of design §5's first table (Grappled with Escape, Frightened, Charmed, condition immunity, swarms, Recharge) has a core test, and every clause left out is a note in PROGRESS.md: a test with no model (core).
2. Every landed block passes B5 against its seed row, and B6 holds for it: a test with no model (core).
3. Every seed row is landed or held with a reason (B7); B2 to B4 hold for every landed block; each has its PROGRESS.md row; the closing PR reports "landed n, held m" with the reasons: a test with no model (core).
4. The table pins a core rev that holds them, and T3 passes with the count floor at n: a test with no model (table).
5. T2 passes, and the Giant Crab fixture replays (T4): a test with no model (table).
6. A scripted Constrictor Snake holds a hero, a scripted Lion frightens one and skips a party-side creature immune to Frightened, each in a seeded fight (T1): a test with no model (table).

Count: 120 monsters accounted for (88 data, 20 rule-bound, 12 with Recharge), 119 to land, the Basilisk held with Petrified until a box brings a way back from stone; 118 blocks to write (Goblin Minion is already on `master`). Unconscious and Deafened went to New trades. The Basilisk's `held` mark lands with the seed (DAT-5). Vision is in core since ENG-54: whether Fr1 and the blocks' Darkvision use it is open for Stas (ENG-59's Status).

# Tasks

One row per design §12 PR; PR 10 is dropped. ENG-53 is its own row before them and is not counted in the 25.

- ENG-53, Restrained (done 2026-12-12: core #103, table pin in table #723).
- Rules and kit (core, serial): DAT-5 seed, self-check, accounting test and brief (PR 1); ENG-56 condition immunity (PR 2); MON-13 pilot blocks (PR 3); ENG-57 monster kit (PR 4, three core PRs); ENG-63 monster kit 2, six parts, ahead of MON-16 (six core PRs, not in design §12; Stas, 2026-12-13); ENG-58 Grappled and Escape (PR 5); ENG-59 Frightened (PR 6); ENG-60 Charmed (PR 7); ENG-61 swarms (PR 8); ENG-62 Recharge (PR 9); ENG-68 monster kit 3, twenty parts for the held blocks (twenty core PRs; Stas, 2026-12-14).
- Blocks (core, serial among themselves, from ENG-57 on): MON-14 to MON-21, the data blocks of CR 0, 1/8, 1/4, 1/2, 1, 2, 3, 4 (PRs 11 to 18, 81 blocks); MON-22 the other 11 grapplers (PR 19); MON-23 Mummy, Quasit and two swarms (PR 20); MON-24 the other 10 Recharge monsters (PR 21).
- Table (serial): API-70 pin after the rules, T2 and T3 (PR 22); CON-71 `by` on the wire (PR 23); MON-25 the policy rule T1 (PR 24); API-71 closing pin (PR 25); API-78 pin after the third kit.
- Not an exit row: CON-72, the held, afraid and charmed lines after the cutover (design PR 26), P2.

25 rows for the 25 PRs (20 core, 5 table, CON-72 among them), plus ENG-53: 26 rows, 25 open, 1 done. Since 2026-12-13: 26 rows for 33 PRs (28 core, 5 table; ENG-57 three, ENG-63 six), plus ENG-53: 27 rows. Since 2026-12-14: 29 rows for 55 PRs (49 core, 6 table, with ENG-53; ENG-68 twenty, API-78 one).

# Status

2026-12-18: Stas (2026-12-18) asked to land the last four; core #159 landed Basilisk (with Petrified), Giant Frog, Mule, Shrieker Fungus, pinned by this PR with core #160 (ENG-71). Landed 128 of 128 box rows, held 0; T3 floor 133. Owners: Shrieker Fungus MON-14, Mule MON-15, Giant Frog MON-16, Basilisk MON-20.

Caution notes for writers: docs/bestiary-use-with-care.md.

done 2026-12-14: every row closed and the six exit rows hold, each on a test with no model. Landed 124 of the 128 box rows (T3 floor 129 at pin faca608, table #764, which counts the blocks already on `master` too), held 4: Basilisk, Giant Frog and Mule in the seed, Shrieker Fungus under B7 (MON-14). Last PRs: table #764 (API-78), #765 (CON-71 recharge fixture), #766 (CON-72, Vera read twice, quoted there).

open, no number. Opened 2026-12-11 at Stas's ask («Давай каждый из этих слайсов найдет свой домик в roadmap - новый или уже существующий milestone»; names approved: «Названия новых коробок - Ок»). Runs in parallel (Stas's brief). Place in the order: `docs/roadmap.md`, section "SRD tier 1".

2026-12-12 07:45Z, Stas in the thread "Map dependencies between milestones": Restrained is the first core PR (ENG-53), and in the fork the hero's core half and this bestiary run in parallel («Оба паралельно»), beside the Rust table's cutover.

2026-12-12 08:21Z, in the same thread (renamed "Plan the road to v1.0"): Stas's go for this milestone's scope, by Yan, and its system design, by Lev (ask 2, «Ok for all recommendation»); they are Proposed in table #722, open on 2026-12-12.

2026-12-12 18:05Z: table #722 merged (Stas's `/lgtm` 18:01Z), scope, design and decision 0132 accepted. Rows filed the same day from design §12: 1 of 26 done (ENG-53), 25 todo, 0 PRs open. Next: DAT-5 (the seed), the only row that waits on nothing open.

2026-12-13 (Yan, from core `master` and the fork's PRs): 4 of 26 rows done (ENG-53, DAT-5 core #112, ENG-56 core #114, MON-13 core #115), ENG-57 partial (core #116 and #117 merged, core #118 open with auto-merge), 21 todo. The pilot landed 3 of 6 as JSON only, under the 4-of-6 trigger: MON-14 to MON-24 repriced in their Status. The kit took 3 core PRs where design §12 priced 1, so the box is 27 PRs (22 core, 5 table) for the same 25 rows. 20 to 25 of the 80 data blocks left to write (by the seed: 17, 7, 13, 13, 6, 12, 7, 5 by band) need a part the kit still lacks (listed in ENG-57's Status); until Stas says where those parts go, such a block is held under B7. Next: ENG-58 (Grappled) and MON-14 (CR 0), once core #118 merges.

2026-12-13 20:58Z, Stas's decision card («Второй набор частей до MON-16»): the parts in ENG-57's Status become a second kit row, ENG-63 (six core PRs, size L), ahead of MON-16, instead of holding those blocks under B7. Blocks that needed a part now wait on its ENG-63 PR (MON-14 to MON-24 Status); Shrieker Fungus stays held (B7). The box is 33 PRs (28 core, 5 table) where it was 27. Rows: 27, 5 done, 1 partial (MON-14), 21 todo; ENG-58 in transit as core #121.

2026-12-14 07:10Z, Stas's decision card («Третий набор целиком»): the 26 blocks held under B7 after MON-24 get a third kit, ENG-68 (twenty core PRs, size L), and a closing pin, API-78. Shrieker Fungus stays held. Rows: 29.

2026-12-14: the third kit is in. ENG-68 done (core #143 to #155, with #152 the breath-test fix), 25 of the 26 held blocks landed, Shrieker Fungus still held (B7). API-78 done: the table pins faca608 and T3's floor is 129. Open: CON-72.
