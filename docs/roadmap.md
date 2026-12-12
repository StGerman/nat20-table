# Roadmap

As of 2026-11-21, main d63e333 (table #461 merged). Kept by Yan (decision 0065); numbers from `git log origin/main`, `gh api`, nat20-runs and Yan's Glass Table plan of 2026-11-21 (scope `docs/scope/glass-table-scope.md` §7). The page of 2026-11-11 (main 4c57c7e) is in `git log -- docs/roadmap.md`. Cards become scenes added 2026-11-28 at main 50dbda9 from table #536 (design and 0109, Proposed); the rest of the page is not re-swept. Section "SRD tier 1" added 2026-12-11 at main 99a6f4f from Stas's decision of that day, with the Arachas row, two new Order rows, a line under "Order now" and three lines under "Waiting on Stas"; nothing else.

## Order

| # | Milestone | Gate (one line) | Status |
|---|---|---|---|
| — | Tech talk demo (December, date not set) | three rehearsals and one recorded full run on the stage SHA; a dress rehearsal the day before the talk | open: CON-19, AGT-135, AGT-136 done; rows 4 to 6 are Stas's at his Mac. The talk moved off 2026-12-02 with no date; Stas picks it (2026-11-21 08:36Z). It no longer gates Glass Table |
| — | Glass Table (the Mac app) | one pair on one signed DMG of the Swift Mac app: the all-AI half from its bundled binaries, then Stas in the app; and Stas plays the Mill on his iPhone over Wi-Fi (scope §4, 9 rows) | closed 2026-11-28 by Stas without the DMG and the pair (decision 0099); the lobby, the DMG and the report from his Mac moved to Sign in with ChatGPT. Before the close: open: scope, design, 0090 merged (table #459); rows merged (table #461); first (Stas 2026-11-21 07:29Z). As of 2026-11-23: the shell is SwiftUI, Tauri dropped (0093, table #482); shell rows AGT-153 to AGT-155, CON-22, CON-23; the Mill on the iPhone targeted 11-28/29; CON-21 waits on the Apple account. The exit pair's dates below predate the shell change |
| — | Sign in with ChatGPT (the table moves to ChatGPT) | one pair on one build, both halves on terra through SIWC, the all-AI half within 50% of a Plus five-hour window (scope §4, 7 rows) | design accepted by Stas 2026-11-21 10:59Z, Narrator on terra; a full switch, not a second provider (11:08Z); scope, 0091 and rows AGT-147 to AGT-152 in table #467; AGT-147 moved in from the backlog at P1. Right after Glass Table (Stas 2026-11-21 08:34Z; "before «Камень A»" is my reading of «сразу после»). Cost (scope §5): 9 to 12 thread-days, uncalibrated; Stas about 1.5 h review, 15 min sign-in, one evening at his Mac for the bench and Langfuse runs, one exit half; runs on his ChatGPT Plus, judge about 0.40 USD a run |
| — | Cards become scenes (`tasks/cards-become-scenes/`) | §12 rows 9 to 11: the timed small run of *Fair in Wend*, Stas at Wendford and the bridge, then 0043's pair (*Fair in Wend* all AI, then Stas on *The Way Back*) on one build | open 2026-11-28, Stas's decision; design and 0109 in table #536, all 13 questions answered. MAP-41 may land now; MAP-41, MAP-42, MAP-43, API-64, ENG-52 run beside Sign in with ChatGPT and registries; MAP-44 right after the scene-pictures-from-portraits work (no row on main); AGT-164 and AGT-165 after AGT-149 and AGT-159. Blocks new cards, not new scenes. Cost under Delivery |
| — | The table in Rust (`tasks/rust-table/`) | exit rows 1 to 6 of its `milestone.md`: parity with no model, then an all-AI full Mill and Stas on the iPhone on one Rust build | open 2026-12-06, Stas's two cards (goal one language; now, with the freeze); design and 0118 in table #634. 25 to 27 PRs, about 23 h of Stas's review, 7 to 9 weeks, cutover late January to early February 2027. Freezes `game/src/` folders as it ports them, so the code rows of Cards become scenes, CON-32 and everything below wait for its cutover |
| — | «Камень A» (the post on the flats) | scope and design in table #417, not merged | waits for Cards become scenes and the M20 scene stake if taken; its 15 cards are rewritten as drawn scenes before its rows (Stas 2026-11-28, design §15). Earlier: after Sign in with ChatGPT (reading above); after Glass Table (Stas 2026-11-21 07:29Z). Exit 12-07 to 12-17 from a go on 11-22 (calendar below); its `escort_dismissed` PR is built for two seats, +5 USD and 10 min of Stas |
| — | Arachas plus glue, now The Godmother | scope and design Proposed, not accepted; exit not yet agreed | after «Камень A»: starts 12-07 to 12-17; not priced. Since then: scope `docs/scope/the-godmother-scope.md` and design `docs/design/the-godmother-system-design.md`, both Proposed. 2026-12-11: gains engine work for SRD tier 1 (Restrained, Recharge, monster spellcasting, forced action); see "SRD tier 1" |
| — | Own hero and prologue | design `docs/design/creation-and-prologue-design.md`, 0119, 0121; no milestone folder | 2026-12-11: carries the SRD tier 1 species, vision and the narrated-spell shell; see "SRD tier 1" |
| — | Things, New trades, SRD bestiary, Wings, Summons (`tasks/things/`, `tasks/new-trades/`, `tasks/srd-bestiary/`, `tasks/wings/`, `tasks/summons/`) | no spec yet | opened 2026-12-11 (Stas); order among them is their waits only; see "SRD tier 1" |
| — | The Silent Mill plus glue | no spec yet | after Arachas (Stas 2026-11-07 19:34Z); not priced, no spec |
| — | Allies in fights («Свои в бою») | — | closed 2026-11-20, rows 10 and 11 not passed (Stas); row 10 moved to AGT-133 |
| 13 | Dramaturg mechanism | — | done 2026-11-16, pair passed first time on b7e737d |
| 12 | Not a passenger | — | closed 2026-11-14, not done (0082) |
| 11 | Word on the road | — | done 2026-11-08 (0066) |
| 10 | Speed and polish | — | done 2026-11-01 (0056) |
| 9 | Living world | — | done 2026-11-06 (0060) |
| 7 | Demo acceptance | — | done 2026-11-05 (0059) |
| 6 | Agents at the table | — | done 2026-10-27 |
| 1–5 | Fighter vs Goblin, repo split, exploration, the party, monsters | — | done 2026-10-16 to 2026-10-23; UPS-1 still open |
| 8 | Upstream proposal | — | dropped 2026-10-18 (0023) |

Order now (Yan, design §15, accepted with §16 question 1, Stas 2026-11-28 «Остальное Да»): Sign in with ChatGPT ‖ registries ‖ Cards become scenes MAP-41 to ENG-52 → AGT-164 and the exit after AGT-149 and AGT-159 → M20 redesigned for drawn scenes, if Stas takes it → «Камень A» rewritten as drawn scenes → Arachas plus glue → the Mill plus glue.

2026-12-11: the rows of Own hero and the five SRD tier 1 boxes sit above the Mill by table position only; that sets no order. Their waits are in "SRD tier 1"; their order is Stas's when a scope is asked.

Earlier order source: Stas, 2026-11-21 07:29Z, on the plan's card (scope header), and 08:34Z in the "Sign in with ChatGPT" thread; the plan recommended «Камень A» first (bid 2); the cost of the chosen order is in the «Камень A» row. No accepted decision record carries this order; the Glass Table scope carries the first part, and nothing on main carries the second.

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

| Box | Rules it carries | Data items it lands | Rule-bound items that land with it | Waits on |
|---|---|---|---|---|
| Own hero and prologue (existing; design, 0119, 0121; no folder) | vision, Darkvision and light (§5, E11), Blinded, Invisible; the narrated-spell shell (core refuses an empty payload today); racial lineage spells | 8 rows: the 7 missing SRD species and one row for the 7 missing Dragonborn ancestries (species in E3 and E4; the ancestries are in no E row yet); the shell carries the 60 narrated items | 6 (3 spells, 3 items) | its own rows |
| The Godmother (existing; scope and design Proposed) | Restrained, Recharge (dice), monster spellcasting, forced action (was «Чужая воля»; Command is already in the scope's Fanatic spells) | Cultist, Giant Wolf Spider | 21 (15 monsters with the Cultist Fanatic and Giant Spider, 4 spells, 2 class features) | its order |
| Things (new) | none of its own | 33 data, 16 narrated magic items | 30 after their rules: 3 Own hero, 6 bestiary, 5 Wings, 4 Summons, 4 water, 8 long tail | the bag: CON-58, CON-59, API-69 (backlog, P2); the narrated-spell shell from Own hero |
| New trades (new) | Weapon Mastery (5 martial classes at level 1), Wild Shape (shape change); level 4 for all classes (ENG-50, ENG-51, ASI) | 8 new classes to level 3 with the SRD subclass; class features of all 12 classes, 44 data and 6 narrated; 39 data and 38 narrated spells | 10 (6 class features, 4 monsters) | Own hero: the clerk offers each new class as a trade |
| SRD bestiary (new; the SRD road, KR B4) | Grappled, Charmed, Frightened, Unconscious, Petrified, Deafened, condition immunity, swarms | 88 monsters | 38 (24 monsters, 6 spells, 6 items, 2 features) | Restrained from the Godmother only; runs in parallel through a content factory and auto-approval |
| Wings (new) | flight (56 items, the biggest rule, L, own design); zones and auras that persist, difficult terrain among them | none | 69 (54 monsters, 10 spells, 5 items) | Walls and cover (`tasks/walls-and-cover/`): navmesh and geometry, UPS-24 and UPS-25 first |
| Summons (new) | summons with a table side, its own design: Find Familiar, Find Steed, Spiritual Weapon, Flaming Sphere, Wild Companion, items | none | 13 (7 spells, 4 items, 1 feature, 1 monster) | none named |
| Water (no folder; after Rooms you can enter, `tasks/rooms-you-enter/`) | water in place layouts, swimming | none | 15 (11 monsters, 4 items) | Rooms you can enter |
| Long tail (backlog, one task per rule later; no files now) | size change, create item, split, item damage, illusion, incorporeal, ethereal, engulf, possession, metamagic; and climb and jump (unplaced, question below) | none | 24 (9 monsters, 5 spells, 8 items, 2 features); 8 of them only need climb and jump | — |

Totals: data 272 = 8 + 49 + 127 + 88 (the Godmother's two are among the bestiary's 88); rule-bound 196 = the fourth column without Things, whose 30 are inside the other rows.

Not priced: no box has a scope. The data counts assume senses, speeds other than walking and condition immunities are dropped with a note until their rule exists (206, 75 and 35 items).

## Waiting on Stas

- Your go for Glass Table code: the start of every date below. The 12-03 start in scope §7 lost its reason when the talk moved (2026-11-21 08:36Z).
- Apple Developer enrolment (99 USD a year, about 15 min, then Apple's review, which is not ours): gates the spike CON-20. Every day it is late moves every date below by a day.
- The spike evening at the Mac, 60 to 90 min, on the go day (CON-20).
- The talk's date, and whether it shows the app (answer under Calendar).
- The core pin freeze at a17ac1f "until after the talk" (tech-talk milestone): keep it until a December date, or lift it now.
- Developer ID and notary key as repository secrets for the `release` workflow (CON-21; signing place answered 2026-11-21 07:46Z).
- The "Sign in with ChatGPT" PR, table #467 (scope, 0091, rows AGT-147 to AGT-152): review and merge, part of its 1.5 h; design accepted 2026-11-21 10:59Z. Later: 15 min to sign in on your Mac, one exit half after the all-AI half passes.
- table #536 (Cards become scenes: design, 0109, the milestone and rows MAP-41 to MAP-44, API-64, ENG-52, AGT-164, AGT-165): review and merge; the rows land only with it.
- Tech talk rows 4 to 6: the traced run, three rehearsals and the recorded run, the dress rehearsal the day before the talk.
- table #417 («Камень A» scope, design, 0087, 0088): open since 2026-11-15, last update 2026-11-20; 14 days untouched on 2026-12-04. It waits behind Glass Table and Sign in with ChatGPT by your order; its review can run beside them so its rows are ready by about 12-03 to 12-10.
- SRD tier 1 (2026-12-11): climb and jump (8 items: Jump, Spider Climb, five items, the Thief's Second-Story Work) is in none of the nine boxes; Wings (movement on the navmesh) or the long tail? I listed it with the long tail until you say.
- SRD tier 1: forced action and the four monsters' rules in the Godmother need Lev's next pass on its Proposed scope and design; neither is edited here. Proposed for that pass (thread, 2026-12-11): the Cultist Fanatic ships without Spiritual Weapon until Summons lands, said trait by trait as scope §3 asks.
- SRD tier 1: no order among Things, New trades, SRD bestiary, Wings and Summons beyond their waits; yours when a scope is asked.
- nat20-runs #3 (flag answers for the Mill run 20-38-39): untouched since 2026-11-03, 18 days. Merge or close.
- UPS-1 (P0, since 2026-10-19): squash merge still on in the fork; Dependabot alerts not readable from a session.

## Calendar from your go

Start G = the day you say go, the Apple account is active and table #461 is merged; earliest 2026-11-22. Calibration as in the plan (scope §7); scope acceptance (1 to 3 of the plan's 4 to 9 days) is already spent, so the rest is 4 to 7 days.

| Step | Low (G = 11-22) | High |
|---|---|---|
| Spike CON-20 on your Mac, one evening | 11-22 | 11-23 |
| Stack AGT-140 to AGT-146, CON-21 built; one review session, two evenings; DMG installed by you | 11-24 | 11-27 |
| Exit pair on one DMG, AI half first | 11-25 | 11-29 (11-30 with one failed pair) |
| Sign in with ChatGPT, 9 to 12 thread-days after (scope §5, uncalibrated), its scope PR merged meanwhile | 12-04 | 12-12 |
| «Камень A», 3 to 5 days after its rows (its scope §7), #417 reviewed meanwhile | 12-07 | 12-17 |
| Arachas, then the Mill | start 12-07 | start 12-17 |

Not priced: a spike that fails (Electron fallback, decision 0090), and Apple's review time.

**The talk date, if it shows the app.**
- Low, 11-28: the pair passed on 11-25, with three rehearsals and the dress rehearsal on that DMG in 2 to 3 evenings.
- High, 12-03: the pair passed by 11-30, plus the same margin.
- Both depend on: the go and an active Apple account on 11-22; the spike passing at the first try; one review session; the pair passing first time.
- Without a passed pair, the DMG exists from 11-24 to 11-27. It can show a scripted scene played live in the app (CON-21's check) and the recorded bench fight replayed in the page (AGT-143). A live `play:card` fight started from the app is in no row.
- On any date, independent of Glass Table: the merged demo. The `night_wolves` fight is played live with `play:card` at the Ink seat in Russian on the release tagged `play-2026-12-02`, with the full run prerecorded. It needs only your rows 4 to 6, about 4 h.

## Delivery

| Milestone | Days scope→exit | PRs | Exit pairs played/passed | Run cost USD | Stas at the table, h |
|---|---|---|---|---|---|
| 11 Word on the road (baseline) | 2.1 | 27 | 3/1 | 35.45 | 1.09 |
| 12 Not a passenger (in progress, 2026-11-11) | 2.98 so far | 4 of 17 planned | 0/0 | 0.00 | 0.00 |
| 13 Dramaturg mechanism | 3.2 | not counted | 1/1 | 18.17 | 0.40 |
| Allies in fights | 6.5 to 7.1 | not counted | 1/0 | 22.13 | 0.66 |
| Glass Table (plan, 2026-11-21) | 4 to 7 (8 with a failed pair) from your go | 10 planned | target 1/1 | 21 to 26 | 0.40 to 0.67 |
| Cards become scenes (plan, 2026-11-28) | not dated: AGT-164 waits on AGT-149 and AGT-159 | 8 to 9 planned | target 1/1 | judge only, 1.60 to 2.40; play on ChatGPT Plus | 0.8 to 1.2 |

- M12, note added 2026-11-21: closed 2026-11-14 not done (0082), 5.5 days from table #336; no exit pair passed. The row above stays as written on 2026-11-11.
- M13: scope table #348 merged 2026-11-13 15:16Z to run 2 on 2026-11-16 (~20:50Z): 3.2 days. Pair on b7e737d: 11.08 AI + 7.09 Stas USD; Stas 23.7 min.
- Allies: scope table #365 merged 2026-11-13 20:48Z to the close on 2026-11-20 (time of day not in the record): 6.5 to 7.1 days. Pair: 13.99 AI (PASS) + 8.14 Stas USD; row 10 failed in Stas's half; Stas 39.6 min.
- PRs for M13 and Allies are not counted in this pass: the stacks share a window (table #411 to #441) and need `GET commits/<sha>/pulls` per row to split; owed at the next `roadmap`.
- Glass Table, plan: Stas 6.3 to 7.9 h in total (review 4.1 to 5.1, at the Mac 2.2 to 4.2); build 148 to 205 USD; runs 39 to 48 USD with one failed pair.

- Cards become scenes, repriced 2026-11-28 with MAP-43 (PR 2b) and MAP-44 (PR 2c): build 183 to 219 USD (was 133 to 144: MAP-41 12 to 14, MAP-42 30 to 32, API-64 15 to 16, ENG-52 38 to 40, AGT-164 30 to 32, AGT-165 8 to 10; plus MAP-43 35 to 50 from MAP-41's three timed examples, MAP-44 15 to 25 with its six pictures outside the price). Stas's review 4.05 to 5.0 h (was 2.8 to 3.5, with table #536; MAP-43 0.75 to 1.0, MAP-44 0.5 with the picture picks). Stas at the table 0.8 to 1.2 h, unchanged: MAP-44 adds no run. Play runs on ChatGPT Plus: two small runs and the pair, each AI half against SIWC's 50% of a five-hour window. A failed pair adds about 2 h of Stas and a day; row 9's timed small run is the cheapest place to find an evening that is too long (risk 1).

Against the baseline: Cards become scenes plan, PRs 0.30 to 0.33, Stas at the table 0.73 to 1.10, run dollars not comparable (play moves to ChatGPT Plus). M13 days 1.5, runs 0.51, Stas 0.37, pairs passed first time. Allies days 3.1 to 3.4, runs 0.62, Stas 0.61, its human half failed. Glass Table from your go: days 1.9 to 3.3, 3.8 with a failed pair (misses the 0.5 target), PRs 0.37, runs 0.59 to 0.73, Stas at the table 0.37 to 0.61.

Cheapest saving for Glass Table: the spike CON-20 first. It finds a shell that does not hold on day 1 for S (11 USD) and one evening; found in CON-21 it costs an evening (1 to 1.5 h of Stas), a redo (21 to 40 USD) and 1 to 3 days per try.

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

## Amendments (proposed; not applied, wait on Stas)

- "Waiting on Stas" lists only asks with no open PR of ours. Why: the section goes stale on every merge. Not applied: `references/roadmap.md` lists "PR to review"; this page lists table #417.
- A sweep re-asks an open row outside every milestone as dead stock only when a milestone closes, once Stas has kept it at a sweep. Why: asking again costs his review minutes for no new fact.
