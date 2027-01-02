# Roadmap

As of 2026-12-24, main cc9d8b0 (table #902 merged 07:22Z); open PRs as they stood that morning. The lines on Things and Tier 1 in the world are of 2026-12-26 (after table #1081), those on saves of 2026-12-29, those on New trades, the Narrator's map notes and cloud deploy of 2027-01-01, the order of the rule-bound boxes of 2027-01-02. Kept by Yan (decision 0065); states from `git log origin/main`, `gh api` and the task files. "Order now", Order and "Waiting on Stas" are rewritten from Stas's decisions of 2026-12-11, 2026-12-12, 2026-12-14 and 2026-12-24; the page of 2026-12-12 (with its own-hero lines of 2026-12-14) and the November order are in `git log -- docs/roadmap.md`. "SRD tier 1", Delivery and Amendments are kept, with notes where a fact changed.

## Order now

The goal is v1.0 = Friends and Family (Stas, 2026-12-11 18:38Z and 18:50Z), on three objectives: Play (a stranger can play it), Build (a stranger can build it), Scale (work does not wait on one person) (20:42Z). v1.0 needs:

- the own hero and prologue;
- cloud deploy (18:38Z). Several sessions in parallel are kept in the same box: at 18:18Z he named them, with cloud deploy, as missing from the roadmap, not as a v1.0 need (Claude's reading; listed as not decided in record 0129);
- saves: a story the player left has no time limit and survives a server failure; before v1.0 a merge may still break an old save (Stas, 22:25Z). Stas, 2026-12-29 21:39Z, on a card, pressed «Сохранения в v1», which says v1 ships later for it. In the cloud deploy box;
- Chapter 1, "The Silent Mill plus glue": one playthrough from making the hero to the end of Arachas, The Godmother inside it;
- SRD tier 1, KR B9 (20:42Z: «B9 нужен к v1.0»), monsters up to CR 4 («рейтинг опасности до 4»), and the whole of it: Stas, 2026-12-24 07:22Z, on a card about the v1.0 scope, pressed «Весь первый ярус SRD» ("the whole SRD tier 1"), against Claude's recommendation. The items that need new engine rules count: Wings (flight and zones), Summons, Water and the long tail come before v1.0, and with them Walls and cover (Wings waits on it) and Rooms you can enter (Water waits on it). For Things all 79 magic items count;
- every tier 1 entry in the world at least once: Stas, 2026-12-24 07:25Z, asked to plan a content pack of NPCs, events and small things that brings flight, the long tail and the other mechanics into v1, so that all of tier 1 appears somewhere in the world. The box is "Tier 1 in the world".

Priorities (Stas, 2026-12-11 18:18Z): 1 own hero and prologue; 2 CON-56 (done 2026-12-19, table #865) and agent turns on rig (decision 0123); 3 nat20 content toward the whole SRD. «Камень» A and B are deprioritised. Levels 5 to 10 wait for Chapter 2 (20:24Z).

Dependency map: <https://claude.ai/artifact/Bxb6tbGe9thQps3Dm3L6qw>. OKR draft: <https://claude.ai/artifact/7mRrq8pVynHy1KCDDHUTnq> (its key results and scores are Claude's draft, not accepted numbers).

Done from the iteration of 2026-12-12 07:45Z (Stas: «1. Да 2. Оба паралельно … 4. Отдавай яну и включи пожалуйста TS leave в ближайшую итерацию»): CON-55, the cutover (exit rows 4 and 5 played on build `b10949b2`, Stas's half 2026-12-13, the all-AI half 2026-12-14); CON-56, the TypeScript leaves (2026-12-19, table #865); ENG-53, Restrained (core #103, pin table #723, 2026-12-12); the hero's core half (core #105 to #109, 2026-12-12); the SRD bestiary (done 2026-12-14, the last four monsters in core #159 on 2026-12-18).

**Now** (on Stas's words of 2026-12-14, 2026-12-24 and 2027-01-01):

1. Own hero and prologue, priority 1 (Stas, 2026-12-14 21:01Z: «Запускай "Свой герой" и пролог до 3-го уровня, вместе с сумкой и листом героя (CON-58/59) - но пожалуйста жди ревью от Copilot минимум 1 прогон»). Gate: `docs/scope/your-own-hero-scope.md` §4 (on main), design §7.1's eleven rows, row 8 the exit pair. Rows: 11 done, 5 partial, 10 todo. Every PR waits for one Copilot round before auto-merge. Stas's half of the pair only after the all-AI half on the same build passes.
2. New trades («Новые ремёсла»; Stas, 2026-12-24; decision 0153): done 2027-01-01, all 67 rows; 122 of the 141 tier 1 spells of levels 0 to 2 are in, and the other 19 are held: Wings 9, Summons 5, the long tail 3, Walls and cover 2 (climb and jump). Things («Вещи»), which ran beside it (decision 0154), is done since 2026-12-26 (table #1081): 58 of the 79 tier 1 magic items are at the table, and the other 21 land with Summons, Wings, Water, the long tail and Walls and cover (climb and jump).
3. Tier 1 in the world (`tasks/tier-one-in-the-world/`): scope and designs accepted (decisions 0155, 0157, 0163, 0164); 33 rows: 11 done, 1 partial, 21 todo on 2026-12-26. The first two quests, «Жёлтый флаг» and «Полный пансион», are written. The content rows that wait on no box: MAP-69 (zone sets), MAP-70 (the people pass) and MAP-73 (the 58 magic items onto people, finds and stocks).
4. Cloud deploy, with several sessions in parallel kept in its box (`tasks/cloud-deploy/`): built by one thread since 2027-01-01, beside the own hero, so that friends get the game through TestFlight (Stas, 20:55Z). At 21:01Z he pressed «Сразу всё облако»: the whole milestone first, with no small always-on server (Claude's recommendation) and no tables on his Mac meanwhile. Rows: 10 done, 13 partial, 9 todo. CON-73 (sign-up, accounts, `/open`) is being built; the build order is in its `milestone.md`. The friend's evening is played from TestFlight; the App Store release gates the store, not this exit.

**Open, not ordered since 2026-12-12:**

- The table in Rust, the rest: CON-48, CON-53, CON-54 partial; the milestone stays open.
- Agent turns on rig (decision 0123): CON-94 merged in table #879, in `tasks/cloud-deploy/`. The describer and suggester come back on it as side agents (CON-54).
- Own hero and prologue, second build, after its exit pair: the kobold, hobgoblin and satyr (CHR-18, E13) and their peoples (MAP-63, E14), with no new pair. The drawn face (E16) is CON-91 in the backlog, P2.
- Cards become scenes: 3 rows done, 10 todo; its code rows waited on the cutover (done) and AGT-149.
- Sign in with ChatGPT: 6 rows partial, 2 todo; what each still needs after the port is for the next sweep.

**Later** (the rest of v1.0):

- Chapter 1: on the Chapter 1 road The Way Back stands before The Godmother, the chapter's last pack; and the glue, which has no doc. The Godmother's scope, design and prototype were accepted with table #721 (merged 2026-12-13 on Stas's `/lgtm`); its rows are `tasks/the-godmother/` (filed 2026-12-13; 1 partial, 20 todo), and the first is G0 (ENG-67, partial), 200 seeded fights of fight 2, which gates the content rows (Stas, 2026-12-13). It waited on the cutover (done 2026-12-14) and Recharge and the Giant Spider in the SRD bestiary (ENG-62, MON-24; the bestiary is done); it waits on the narrated-spell shell for Light and Thaumaturgy (ENG-55, done 2026-12-12), Cards become scenes (API-64, ENG-52, MAP-41, MAP-42), MAP-13 and the registries milestone. The company reaches level 3 by the engine's level-up (decision 0119). Its scope §7 also makes a farm state wait on «Камень A», which is off the road; the design defers that to one read line with no carrier yet (design §9), so nothing in the pack waits on it.
- SRD tier 1, the rule-bound boxes, before v1.0 since 2026-12-24. Stas ordered them on 2027-01-02 (00:26 in Jerusalem): first Summons and the long tail («Призыв и мелкие правила»); then Walls and cover with Rooms you can enter and Water («Стены + комнаты и вода»), climb and jump with the walls («лазание и прыжки вместе со стенами», 00:35); Wings last («Полёт последним»). Each has a folder in `tasks/` that names what waits for it. The long tail's scope and design were accepted 2027-01-02, and its rows are filed (19 with the smith's four); Summons's scope and design were accepted the same day (10:27Z), and its 15 rows are filed; the others have no spec and no rows.
- The front door (a true README, CONTRIBUTING, how to pick a task): owned by Stas or his PR and marketing colleague (2026-12-12 07:45Z answer 3). The store-readiness check (Apple account, App Review, the privacy policy, OpenAI's answer to the interest form): owned by Rozalia, after the New Year (Stas, 2026-12-15). No answer to the form of 2026-12-14 was found in his mail on 2027-01-02; it is sent again once the website is ready (Stas, the same day). Not a Claude thread; no rows.
- A landing page: one simple page with what a newcomer needs to know about the project (his colleague's advice; Stas, 2026-12-12 07:47Z: not now, rate it against the objectives and place it here). Rated on the OKR draft's 0 to 3 scale, Claude's rating: Play 1, Build 2, Scale 1. It pays once a stranger has something to open from it: the front door for a builder, a playable v1.0 for a player, so it comes with the front door and no earlier. English first; a Russian first draft exists as the buy-in page of 2026-12-11. No rows, no owner named.

Off the road to v1.0: «Камень A» (deprioritised 2026-12-11), spells copied from scrolls (after v1.0, Stas, 2026-12-27), the Narrator's own notes on the map (after v1.0, Stas, 2027-01-01), the tech talk (closed 2026-12-12, not held), the backlog milestones below.

Record 0129 (what v1.0 is and its order) merged with table #719 on 2026-12-12; its index row still says Proposed. No record carries the decision of 2026-12-24; it stands on Stas's card quoted above.

## Order

| # | Milestone | Gate (one line) | Status |
|---|---|---|---|
| — | Own hero and prologue (`tasks/own-hero/`) | scope §4: design §7.1's eleven rows, ending with the pair, Stas's half after the AI half passed | open, priority 1: 11 rows done, 5 partial, 10 todo. Plan: 21 PRs, Stas 6 to 6.5 h, 6 to 10 days to the pair |
| — | Things (`tasks/things/`) | seven rows in its `milestone.md`; decision 0154 | done 2026-12-26: 58 of the 79 tier 1 magic items; the other 21 land with Summons, Wings, Water, the long tail and Walls and cover |
| — | New trades (`tasks/new-trades/`) | design §14's nine exit rows, ending with three all-AI live scenes (Druid in a form, Bard's die out of a fight, Hunter's mark) | done 2027-01-01: 67 rows; spells landed 120, held 21 |
| — | What never worked at the table (`tasks/what-never-worked/`) | design §13, rows E1 to E20, ending with Stas's Mill after the live yard and storeroom passed; no exit pair | done 2027-01-01 on Stas's Mill: 19 rows; design, 0174 and 0177 accepted 2026-12-29 |
| — | Tier 1 in the world (`tasks/tier-one-in-the-world/`) | `nat20-dev coverage --exit` green: every tier 1 entry placed or on Stas's hold list; one live fight with a compelled hero; no exit pair | open: 33 rows on 2026-12-26: 11 done, 1 partial, 21 todo; not priced beyond scope §8 |
| — | The table in Rust (`tasks/rust-table/`) | its exit rows 1 to 6: parity with no model, an all-AI full Mill and Stas on the iPhone on one Rust build, no TS left | open: 10 rows done (CON-55 and CON-56 among them; rows 4 and 5 on `b10949b2`); CON-48, 53, 54 partial |
| — | Cards become scenes (`tasks/cards-become-scenes/`) | its rows 9 to 11: the timed small run, Stas at Wendford and the bridge, then 0043's pair | open: 3 rows done, 10 todo; rewritten for decision 0124 (table #692) |
| — | Sign in with ChatGPT (`tasks/sign-in-with-chatgpt/`) | scope §4, the pair on terra through SIWC | open: 6 rows partial, 2 todo |
| — | People, places and the picture book (`tasks/registries/`) | its exit, ending with Stas playing the Mill on the iPhone (AGT-160) | open: 5 rows partial, 5 todo |
| — | The Godmother, inside Chapter 1, after The Way Back (`tasks/the-godmother/`) | its exit rows 1 to 38 (scope §4 and design §15), ending with the pair on one build; G0's table read by Stas first | open: 1 row partial (ENG-67, G0), 20 todo; scope, design and prototype accepted with table #721; not priced |
| — | Chapter 1 glue, "The Silent Mill plus glue" (no folder) | no spec yet | from making the hero to the end of Arachas (Stas, 2026-12-11 18:50Z) |
| — | Cloud deploy (`tasks/cloud-deploy/`) | scope §4 rows 1 to 11, ending with a friend from TestFlight at the cloud table, who leaves and comes back another day | open, in Now since 2027-01-01: 11 rows done, 14 partial, 7 todo; scope, design and 0128 accepted 2026-12-12; saves added 2026-12-29, CON-146 to CON-151 |
| — | Summons (`tasks/summons/`) | design §15's ten rows, ending with one live scene, all AI, at level 3 and sixteen typed phrases; no exit pair, 0 h of Stas at the table | open: scope, design and 0183 accepted 2027-01-02; 15 rows, all todo, ENG-66 of The Godmother among them; 18 PRs with the three pins; first is ENG-121, which the long tail's split waits on too |
| — | Long tail (`tasks/long-tail/`) | scope §6's nine rows, ending with two short all-AI scenes and the app's screens; no exit pair, 0 h of Stas at the table | open: scope, design and 0185 accepted 2027-01-02; 19 rows, all todo, four of them the smith (0186); split waits on ENG-121, the first core PR of Summons |
| — | Walls and cover, Rooms you can enter, Water (`tasks/walls-and-cover/`, `rooms-you-enter/`, `water/`) | no spec yet | v1.0 gate since 2026-12-24; second (Stas, 2027-01-02), in this sequence, since a door needs a wall and Water waits on Rooms; no rows |
| — | Wings (`tasks/wings/`) | no spec yet | v1.0 gate since 2026-12-24; last of the rule-bound boxes (Stas, 2027-01-02); waits on Walls and cover; no rows |
| — | Hide and Stealth (`tasks/hide-and-stealth/`) | no spec yet | opened 2026-12-24 (Stas, on New trades' scope question 4); no rows; whether it gates v1.0 is not said |
| — | Spells copied from scrolls (`tasks/spells-from-scrolls/`) | no spec yet | after v1.0 (Stas, 2026-12-27, on the spellbook design's question 3); no rows |
| — | Trust the Narrator (`tasks/trust-the-narrator/`) | design §11, rows T1 to T13, ending with Stas's rewritten Mill after the live scenes passed; no exit pair | open, in work since 2027-01-02: 16 rows; design and 0182 accepted that day |
| — | The Narrator writes on the map (`tasks/narrator-map-notes/`) | no design yet | after v1.0 (Stas, 2027-01-01); takes up option C of decision 0104; no rows |
| — | SRD bestiary (`tasks/srd-bestiary/`) | — | done 2026-12-14: every row closed, the six exit rows on tests with no model; last four monsters core #159, 2026-12-18 |
| — | «Камень A» (no folder) | scope, design, 0087, 0088 on main (table #417, merged 2026-12-03) | deprioritised (Stas, 2026-12-11 18:18Z); no rows |
| — | Tech talk demo (`tasks/tech-talk/`) | — | closed 2026-12-12, not held (Stas, 08:21Z); CON-19, AGT-135, AGT-136 done |
| — | Glass Table | — | closed 2026-11-28 without the DMG and the pair (0099) |
| — | Allies in fights | — | closed 2026-11-20, rows 10 and 11 not passed |
| 13 | Dramaturg mechanism | — | done 2026-11-16, pair passed first time on b7e737d |
| 12 | Not a passenger | — | closed 2026-11-14, not done (0082) |
| 11 | Word on the road | — | done 2026-11-08 (0066) |
| 10 | Speed and polish | — | done 2026-11-01 (0056) |
| 9 | Living world | — | done 2026-11-06 (0060) |
| 7 | Demo acceptance | — | done 2026-11-05 (0059) |
| 6 | Agents at the table | — | done 2026-10-27 |
| 1–5 | Fighter vs Goblin, repo split, exploration, the party, monsters | — | done 2026-10-16 to 2026-10-23; UPS-1 still open |
| 8 | Upstream proposal | — | dropped 2026-10-18 (0023) |

Not priced here. The prices that exist are where they were written: the rust-table rows in their task files, Cards become scenes under Delivery, Sign in with ChatGPT in its scope §5 with that section's amendments of 2026-11-28 (written for the TS table), and The Godmother's scope §7, which says it is not priced. The port's own calendar price (7 to 9 weeks, still in `tasks/rust-table/milestone.md`) is out of date: the port was rewritten over a weekend (Stas, 2026-12-11).

## Backlog milestones

Not ordered, no spec, no number unless its bullet gives one (Stas, review of table #337, 2026-11-08).

- The player as a merchant (maybe the shop that `docs/scope/living-world-scope.md` §4 and decision 0057 number M17)
- Telegram
- A smarter table
- Stake before the roll, working number M20: design `docs/design/stake-before-the-roll.md` (Proposed), decision 0083; no rows until Stas takes it out of the backlog (2026-11-15 22:06Z). Its design is written against cards: redone for drawn scenes after Cards become scenes, before any row (design 0109 §16 question 1, 2026-11-28)

## SRD tier 1 (KR B9, a v1.0 gate), 2026-12-11

Stas, 2026-12-11, in a thread: «Давай каждый из этих слайсов найдет свой домик в roadmap - новый или уже существующий milestone»; then «1. Новых ремёслах 2. Названия новых коробок - Ок 3. Внести это в docs/roadmap.md и создать папки вех через Яна одним PR - Да». Count: <https://claude.ai/artifact/2wPSW5KQkWmdSDGCZH9jc5> (method and tables); the per-item list is a CSV in the project's shared files, `srd-coverage/tier1-classification-2026-12-11.csv`, not in this repo.

The Rust port's freeze (row "The table in Rust") holds `game/src/` only. Core work in the fork (stat blocks, spells, items, rules) runs beside it; a box's table-side work (seat lines, sheet, clerk) waits for the cutover like everything else. Tier 1: monsters CR 4 and under, spells of levels 0 to 2, common and uncommon magic items, the 9 SRD species, the 12 classes to level 4 with their one SRD subclass.

468 items missing: 272 data only (60 of them narrated: the engine records the cast, the Narrator tells it), 196 need one of 32 engine rules. "Lands" counts an item in the last box its rules need, taking the boxes in table order.

2026-12-12: Restrained moved from the Godmother to its own first core PR, ENG-53 in the SRD bestiary (Stas, 07:45Z). The table below still counts it with the Godmother; the counts are not redone, because the per-item list is not in this repo.

2026-12-24: the whole of tier 1 gates v1.0, the rule-bound items included (Stas, 07:22Z, card option «Весь первый ярус SRD», against Claude's recommendation), and every entry appears in the world at least once (07:25Z). Recount the same day: full tier 1 is 217 monsters, 141 spells and 79 magic items (plus the 63 class features and 8 species rows missing on 2026-12-11). In core at fork `master` 94782d6 (the table's pin): 131 monsters, 45 spells, 0 magic items. Placed in the world (nat20-studio at `content.lock` bd76b5a): 9 monsters, 27 spells, 0 magic items. The per-item list is `srd-coverage/tier1-in-the-world/tier1-in-the-world-2026-12-24.csv` in the project's shared files, not in this repo. The table below keeps the counts of 2026-12-11.

| Box | Rules it carries | Data items it lands | Rule-bound items that land with it | Waits on |
|---|---|---|---|---|
| Own hero and prologue (existing; design, 0119, 0121; `tasks/own-hero/`) | vision, Darkvision and light (§5, E11), Blinded, Invisible; the narrated-spell shell (core refuses an empty payload today); racial lineage spells | 8 rows: the 7 missing SRD species and one row for the 7 missing Dragonborn ancestries (species in E3 and E4; the ancestries are in no E row yet); the shell carries the 60 narrated items | 6 (3 spells, 3 items) | its own rows |
| The Godmother (existing; scope and design Proposed) | Recharge (dice), monster spellcasting, forced action (was «Чужая воля»; Command is already in the scope's Fanatic spells); Restrained until 2026-12-12, now ENG-53 | Cultist, Giant Wolf Spider | 21 (15 monsters with the Cultist Fanatic and Giant Spider, 4 spells, 2 class features) | its order |
| Things (new) | none of its own | 33 data, 16 narrated magic items | 30 after their rules: 3 Own hero, 6 bestiary, 5 Wings, 4 Summons, 4 water, 8 long tail | the bag: CON-58, CON-59 (P1, in the own hero since 2026-12-14), API-69 (P2, backlog); the narrated-spell shell from Own hero |
| New trades (new) | Weapon Mastery (5 martial classes at level 1), Wild Shape (shape change); level 4 for all classes (ENG-50, ENG-51, ASI) | 8 new classes to level 3 with the SRD subclass; class features of all 12 classes, 44 data and 6 narrated; 39 data and 38 narrated spells | 10 (6 class features, 4 monsters) | Own hero: the clerk offers each new class as a trade |
| SRD bestiary (new; the SRD road, KR B4) | Grappled, Charmed, Frightened, Unconscious, Petrified, Deafened, condition immunity, swarms; Restrained (ENG-53) | 88 monsters | 38 (24 monsters, 6 spells, 6 items, 2 features) | ENG-53, and its own scope and design before any other row; runs in parallel through a content factory and auto-approval |
| Wings (new) | flight (56 items, the biggest rule, L, own design); zones and auras that persist, difficult terrain among them | none | 69 (54 monsters, 10 spells, 5 items) | Walls and cover (`tasks/walls-and-cover/`): navmesh and geometry, UPS-24 and UPS-25 first |
| Summons (new) | summons with a table side, its own design: Find Familiar, Find Steed, Spiritual Weapon, Flaming Sphere, Wild Companion, items; riding (design, 2027-01-02) | none | 13 (7 spells, 4 items, 1 feature, 1 monster) | none |
| Water (`tasks/water/`; after Rooms you can enter, `tasks/rooms-you-enter/`) | water in place layouts, swimming | none | 15 (11 monsters, 4 items) | Rooms you can enter |
| Long tail (`tasks/long-tail/`) | size change, create item, split, item damage, illusion, incorporeal, ethereal, engulf, possession, metamagic | none | 16 (9 monsters, 3 spells, 3 items, 1 feature) | — |
| Walls and cover (`tasks/walls-and-cover/`) | walls and cover on the navmesh; climb and jump (Stas, 2027-01-02) | none | 8 (2 spells, 5 items, 1 feature), all of them on climb and jump | UPS-24 and UPS-25 first |
| Tier 1 in the world (new, 2026-12-24; `tasks/tier-one-in-the-world/`) | Compelled, the one rule for possession, the curse, Suggestion and Command (decision 0157), on ENG-65's core | placement of every tier 1 entry in Wend (scenes, people, stocks, nine quests); the four lycanthropes (MON-28), and what the Godmother's rows left out (DAT-15) | — | each box above, as its rules land; Wave 0 on DAT-14, API-98, ENG-64 for its casters and Cards become scenes for its drawn scenes |

Totals: data 272 = 8 + 49 + 127 + 88 (the Godmother's two are among the bestiary's 88); rule-bound 196 = the fourth column without Things, whose 30 are inside the other rows.

Not priced: no box has a scope. The data counts assume senses, speeds other than walking and condition immunities are dropped with a note until their rule exists (206, 75 and 35 items).

## Waiting on Stas

- Cloud deploy, your hands: one `terraform apply` in your AWS account and the first Fly app setup with its spending limit (CON-78); the picture on your iPhone on cellular (CON-103), before CON-104; the app record in App Store Connect with the friends' addresses; the friend's evening (CON-81), after the cheaper exit rows passed on the same build.
- Saves, before v1.0 ships: may a merge still delete a friend's story (spec §10)?
- Hide and Stealth (opened 2026-12-24): does it gate v1.0, and where does it go in the order?
- Own hero: your half of the pair, only after the all-AI half on the same build passed; one sitting (3 to 3.5 h) or two evenings (scope §9).
- The front door: yours or your colleague's (2026-12-12). The store-readiness check: Rozalia's, after the New Year (2026-12-15). Nothing on the page moves them.
- UPS-1 (P0, since 2026-10-19): squash merge is still on in the fork (`allow_squash_merge` true on 2026-12-24); Dependabot alerts are not readable from a session.

## Delivery

| Milestone | Days scope→exit | PRs | Exit pairs played/passed | Run cost USD | Stas at the table, h |
|---|---|---|---|---|---|
| 11 Word on the road (baseline) | 2.1 | 27 | 3/1 | 35.45 | 1.09 |
| 12 Not a passenger (in progress, 2026-11-11) | 2.98 so far | 4 of 17 planned | 0/0 | 0.00 | 0.00 |
| 13 Dramaturg mechanism | 3.2 | not counted | 1/1 | 18.17 | 0.40 |
| Allies in fights | 6.5 to 7.1 | not counted | 1/0 | 22.13 | 0.66 |
| Glass Table (plan, 2026-11-21) | 4 to 7 (8 with a failed pair) from your go | 10 planned | target 1/1 | 21 to 26 | 0.40 to 0.67 |
| Cards become scenes (plan, 2026-11-28) | not dated: AGT-164 waits on AGT-149 and AGT-159 | 8 to 9 planned | target 1/1 | judge only, 1.60 to 2.40; play on ChatGPT Plus | 0.8 to 1.2 |
| What never worked at the table | 2.9 | 21 of 14 planned | none (no exit pair) | 5.75 for Stas's Mill, as API prices | 1.04 |

- M12, note added 2026-11-21: closed 2026-11-14 not done (0082), 5.5 days from table #336; no exit pair passed. The row above stays as written on 2026-11-11.
- M13: scope table #348 merged 2026-11-13 15:16Z to run 2 on 2026-11-16 (~20:50Z): 3.2 days. Pair on b7e737d: 11.08 AI + 7.09 Stas USD; Stas 23.7 min.
- Allies: scope table #365 merged 2026-11-13 20:48Z to the close on 2026-11-20 (time of day not in the record): 6.5 to 7.1 days. Pair: 13.99 AI (PASS) + 8.14 Stas USD; row 10 failed in Stas's half; Stas 39.6 min.
- PRs for M13 and Allies are not counted in this pass: the stacks share a window (table #411 to #441) and need `GET commits/<sha>/pulls` per row to split; still owed.
- Glass Table, plan: Stas 6.3 to 7.9 h in total (review 4.1 to 5.1, at the Mac 2.2 to 4.2); build 148 to 205 USD; runs 39 to 48 USD with one failed pair. Note added 2026-12-12: closed 2026-11-28 without the DMG or the pair (0099), so no actuals; the row stays the plan.
- Cards become scenes, repriced 2026-11-28 with MAP-43 (PR 2b) and MAP-44 (PR 2c): build 183 to 219 USD (was 133 to 144: MAP-41 12 to 14, MAP-42 30 to 32, API-64 15 to 16, ENG-52 38 to 40, AGT-164 30 to 32, AGT-165 8 to 10; plus MAP-43 35 to 50 from MAP-41's three timed examples, MAP-44 15 to 25 with its six pictures outside the price). Stas's review 4.05 to 5.0 h (was 2.8 to 3.5, with table #536; MAP-43 0.75 to 1.0, MAP-44 0.5 with the picture picks). Stas at the table 0.8 to 1.2 h, unchanged: MAP-44 adds no run. Play runs on ChatGPT Plus: two small runs and the pair, each AI half against SIWC's 50% of a five-hour window. A failed pair adds about 2 h of Stas and a day; row 9's timed small run is the cheapest place to find an evening that is too long (risk 1). Note added 2026-12-12: repriced again in its milestone file for 0115 (build 251 to 310 USD, review 5.6 to 7.25 h); 0124 (table #692) shrinks MAP-42 and grows API-64, not yet repriced.
- What never worked at the table: design table #1133 merged 2026-12-29 21:49Z to the end of Stas's game 2027-01-01 20:08Z. 15 PRs here and 6 in the fork; two in nat20-studio and two in nat20-app are not counted. Seven over the plan: one from the live rows, six from his game. The live runs of one scene drew on the ChatGPT subscription and are not priced; the game's 5.75 USD is what its tokens cost at API prices.
- The table in Rust has no Delivery row until the milestone closes; its price is in `tasks/rust-table/milestone.md`. Note added 2026-12-24: its exit pair passed on `b10949b2`, Stas's half (row 5) on 2026-12-13, 52.8 min, and the all-AI half (row 4) on 2026-12-14 (CON-55's Status); CON-48, CON-53, CON-54 are still partial.

Against the baseline: Cards become scenes plan, PRs 0.30 to 0.33, Stas at the table 0.73 to 1.10, run dollars not comparable (play moves to ChatGPT Plus). M13 days 1.5, runs 0.51, Stas 0.37, pairs passed first time. Allies days 3.1 to 3.4, runs 0.62, Stas 0.61, its human half failed.

Cheapest saving for the cutover pair: Stas plays row 5 only after row 4's all-AI Mill passed on the same build. A failed human half costs Stas his time at the table again and a day (Allies, the last failed human half: 0.66 h; the rust-table milestone prices rows 4 and 5 at about 0.75 h); a failed all-AI half costs none of his time. Note added 2026-12-24: the cutover pair was played the other way round, Stas's half first, and both halves passed; the same saving applies to the own hero's pair.

## Amendments (proposed; rules silent, followed here)

- A milestone gets a number only when its `milestone.md` in `tasks/` carries a `number` (decision 0085); later work is listed unnumbered, in Stas's order, with its source. Why: numbers in accepted records (the shop as M17) have drifted from the order.
- "PRs" counts merged table and core PRs that carry the milestone's rows, its scope PR included; fixes stacked on top after the exit pair count to the next milestone. Why: one rule for every row.
- "Run cost" counts every run whose `build.table_commit` is in a milestone PR, failed runs and lone halves included. Why: stack builds are squashed away and never reach main.
- "Days scope→exit" ends at the exit record; with none, at the last merge of the milestone's PRs, or at the close by Stas. Why: Allies and M12 closed without a passed exit.
- A pair counts as played once its all-AI half has run. Why: M11 pair 2 cost 8.82 USD with no human half.
- For a milestone that ships a packaged app, "the same build" (0043) means the same signed package, and the AI half runs from its bundled binaries. Why: a checkout run does not test the host the human plays on. Answered yes by Stas for Glass Table (scope §9 question 6); not yet a general rule.
- A spike that merges no code may run beside the open milestone when Stas names its row independent. Why: it retires risk before the build is priced as firm. Not used: Stas chose Glass Table first, so CON-20 runs in its own milestone.
- A milestone's rows may be written in its design's own PR once Stas has answered the design's questions; they reach main only with the design. Why: `yan.md` allows rows only for a merged spec and design, and the registries and Cards become scenes rows were both written this way on 2026-11-28.
- The scope litmus, in `.claude/skills/yan/references/scope.md` step 5: about 5 real player phrases, and for each whether play gets better; fewer than 3 better goes to Stas as a question, not a stop. Why: Stas accepted it (design 0109 §16 question 13); added by table #536.
- A task's `pri` changes on Stas's quoted words, with the quote and its time in the Status note. Why: `yan.md` lists states, sizes and Status notes, not `pri`; CON-58 and CON-59 went to P1 this way (2026-12-11 18:32Z).
- A task Stas names before its milestone has a scope goes in the folder of the box it unblocks, and that milestone's Tasks line says it came ahead of the scope. Why: ENG-53 has no box of its own, and The Godmother has no folder.

## Amendments (proposed; not applied, wait on Stas)

- "Waiting on Stas" lists only asks with no open PR of ours. Why: the section goes stale on every merge. Not applied: `references/roadmap.md` lists "PR to review"; this page lists the open PRs that wait for his `/lgtm`.
- A sweep re-asks an open row outside every milestone as dead stock only when a milestone closes, once Stas has kept it at a sweep. Why: asking again costs his review minutes for no new fact.
