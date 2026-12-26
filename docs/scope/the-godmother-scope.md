# The Godmother («Крёстная», the lair under the Barrow Oak): scope

Status: Proposed. Drafted 2026-11-23 on main f5a036a at Stas's ask («Давай скоуп сейчас»); §9 answered by Stas (§10); merged with the design in table #492 (2026-12-03). Redrawn 2026-12-12 on main 5cecc6a with Stas's agreement (§11); its questions decided by Stas on 2026-12-12, 17:28Z and 17:53Z (§11.3), and Proposed until his `/lgtm`. No number (decision 0085: a milestone gets one in its `milestone.md`); no folder in `tasks/`.
Inputs: the concept, version 2 (<https://claude.ai/artifact/GDdBxPPt4tWC8tL55vcm5y>, copy `/mnt/project-files/demo/arachas-in-wend-concept.md`); Lev's review and Zoya's read of 2026-11-16, 33 items, approved by Stas 2026-11-23 20:15Z (<https://claude.ai/artifact/EFK8DGAun4PCiggVLyUtuF>); `docs/scope/dramaturg-mechanism-scope.md` §3 (the shelved inputs); `docs/design/m13-system-design.md` §12 (the debts left to this pack). For the redraw: `docs/roadmap.md` (Order now, SRD tier 1, Waiting on Stas), `tasks/srd-bestiary/ENG-53.md`, decisions 0109, 0115, 0119 and 0124, `docs/design/the-godmother-system-design.md` §9, §16 and §17.
Order (`docs/roadmap.md`, 2026-12-12): the Godmother sits inside Chapter 1, "The Silent Mill plus glue" (making the hero, the prologue, the Mill, *The Way Back*, the Godmother; Stas 2026-12-11 18:50Z, *The Way Back* placed before this pack by Stas 2026-12-12 17:28Z), a v1.0 need. Chapter 1 brings the company to level 3 (decision 0119), so the company arrives here at level 3. It waits on MAP-13 (todo), the registries milestone (`tasks/registries/`, open), and, for every table-side PR, the Rust table's cutover (CON-55, table #713 open) and the TypeScript leaving (CON-56): table code is built in Rust after the cutover. Its core work runs in the fork beside the cutover, after ENG-53. The November order (Glass Table, Sign in with ChatGPT, the registries, «Камень A», then this) is history: «Камень A» is off the road to v1.0 (Stas 2026-12-11 18:18Z).

## 1. Goal

A third quest on the Wend map, at the Barrow Oak, in which what the party did on the road and at the Mill is met again in a scene, the children are not all saved for free, and the company's decision about Nell Hale at dawn, voted with the human first and able to outvote him, is answered on the next contract. The dawn also carries the question of what becomes of the children whose families gave them away because they could not feed them: her death feeds nobody, and scene 6 does not hand them back as if that were solved (Stas 2026-12-12 17:48Z; the carrier is the design's).

## 2. In

1. **The pack `the_godmother`** at the map's place `barrow_oak`: six scenes, two fights, one day and one night on site, about 95 minutes; prose and DM notes in the pack's own text (CC-BY-4.0). The hill folk call the spider «Крёстная» / the Godmother; her true name, Трум / Thrum, is known to the Narrator and said only by Nell, under the oak, from the hum she hears with her palm on the oak's roots; the spider never told her anything, no mechanism reads the name, and the world does not say whether Nell is a priestess or a girl who sat too long in the dark (Stas 2026-12-12 17:53Z). She is a beast: she never speaks and never yields. Nothing is taken from *The Lair of Arachas* but a plot outline (missing children, a cult, a lair), which is an idea; no name, text, map or art, so no attribution and no change to Rule 7 (§10 answer 5). The first content PR renames the map's `pack_slot` (`lair_of_arachas` today, checked 2026-12-12) and the assertion in `crates/nat20-world/tests/worlds.rs`. Where the pack's text is written and under which licence moves if decision 0127 (table #717, open) merges: the writers' content goes to nat20-studio at CON-56. This scope does not decide that.
2. **A scene reads a deed** (the one new system; carrier B of the M13 scope §3): what a scene opens with depends on deeds the world holds (the shape is Lev's; see the redraw below). The deeds read are those main already writes: `wenna_saved`, `snitt_yielded` or `yard_to_the_end`, the six Wendford answer deeds the M13 design left to this pack (`named_self_for_the_goblin`, `said_the_goblin_should_have_died`, `gave_osric_no_name`, `told_osric_they_fought_to_the_last`, `sent_the_hill_kin_to_the_blades`, `asked_osric_about_the_yielded`), `killed_col`, `killed_dunn`, `col_owes_blades`, `heard_of_the_low_fires`, `robbed_cairn` or `left_the_cairn_stones`, and the five `salt_on_credit` deeds (`paid_for_the_ridge_salt`, `fenn_gave_credit`, `fenn_said_no`, `gave_fenns_salt_to_bald_hill`, `passed_the_ridge_farm`), and the four deeds Nell's own record remembers from `the_fair_price` (`sold_salt_at_their_price`, `made_way_through_wendford`, `talked_wendford_down`, `showed_wendford_the_toll`), read where the party faces her. `killed_gritch` and MAP-13's deed are not read here. «Камень A»'s farm deed is not read: that quest is off the road to v1.0, so the farm has four states, not five (§11).
   Redraw: a scene is one text file the Narrator stands (decision 0115), so "a variant chosen by `if`" is the need, not the shape. What this scope needs: when a scene opens, the deeds it reads decide who is there, which spawn comes, whether a surprise holds, and which line the Narrator is handed, and the engine, not the Narrator's memory, says which reads held. How a text scene carries that is Lev's (§6 question 1).
3. **Four monsters into core** (fork `master`, decision 0120), from SRD 5.2.1: Cultist, Cultist Fanatic, Giant Spider, Giant Wolf Spider, then the pin. Checked on `master` at 8e7a26e (2026-12-12): none of the four is in `assets/registries/monsters/`; Hold Person is in `spells/`; Command, Spiritual Weapon, Light, Thaumaturgy and a Web action are not. Restrained is not this scope's: it is ENG-53, the SRD bestiary's first core PR (Stas 2026-12-12 07:45Z), and this scope depends on it. What lays Restrained here, the Giant Spider's Web, is this scope's (ENG-53's own note). Three core rules come in with these monsters (the roadmap's SRD tier 1 table, row "The Godmother"):
   - **Recharge (dice)**, for the Giant Spider's Web. Core's `RechargeRule` on `master` has `turn`, `short_rest`, `long_rest`, `daily` and `never`, and no roll to recharge.
   - **Monster spellcasting**, for the Cultist Fanatic. A monster definition on `master` has `abilities`, `actions`, `brain`, `challenge_rating`, `creature_type`, `effects`, `factions`, `gear`, `hit_points`, `saving_throws`, `size`, `skills` and `speed`: no spells, no slots, no uses per day.
   - **Forced action** (was «Чужая воля»), for Command in the Fanatic's spells. Nothing on `master` makes a creature take a named act on its turn; Charmed is not there either (it is the bestiary's).
   The Cultist and the Giant Wolf Spider are data only. Climb speeds and senses are dropped with a note until their rule exists, as the tier 1 count assumes (`srd-coverage/tier1-classification-2026-12-11.csv`, project files). Each core PR quotes the SRD 5.2.1 block and says trait by trait what is built and what is left out (design §7). The Fanatic ships with her whole list (Stas 2026-12-12 17:53Z): **Spiritual Weapon** is built here, in its own core PR, as an effect with a position (2024 rules: a force, not a creature), not waiting for Summons; Light and Thaumaturgy ride the narrated-spell shell built in the own-hero milestone, which is a dependency of this scope.
4. **Sleepers the engine can count.** Not every sleeper wakes for free: one the party did not reach in time does not wake, and the engine's count writes `all_sleepers_woke` or `a_sleeper_did_not_wake` at the fight's end (decision 0070). Scene 6 reads it. The design says what "in time" is (§6 question 3), under one constraint and one guarantee. The constraint: a fight that ends early by surrender never costs a child nobody had a turn to reach. The guarantee, in Stas's words, «должен быть шанс пройти без гибели спящих»: there must be a chance to get through with no sleeper dead. A path with every sleeper alive exists for a level 3 party of four that also fights, and decision 0097's count stands only with it (Stas 2026-12-12 17:53Z).
5. **Two fights at level 3 for a party of four**, seven and eight creatures, one Cultist Fanatic in the pack: fight 1 on Bald Hill, 575 XP (Hesta or a neighbour as a Cultist, 2 Cultists, 2 Giant Spiders, 2 Giant Wolf Spiders); fight 2 under the oak, 1050 XP and eight creatures (the Godmother as a Giant Spider, a second Giant Spider, Nell as the Cultist Fanatic, 2 Cultists, 3 Giant Wolf Spiders; §10 answer 2). If the signal fire was lit, two more Giant Wolf Spiders arrive in round 3 (100 XP, ten creatures); that is the price of a failed scene 4, outside the cap. Surrender through the conditions the contract has (`standing_at_most`, `hp_fraction_at_most`, and a leader down, which fight 2 uses for the Godmother). Hesta and Nell carry `npc`. A lost fight writes a loss deed and closes the pack in that world: the children are lost, Wendford meets the next contract with it, and no second company may reopen it (Stas 2026-12-12 17:53Z).
6. **Every deed the pack writes has a reader in the same pack or in item 7's reader.** By concept: `hesta_known`, `party_ambushes`, `back_way`, `nell_doubts`, the promise to the captive, the cultists spared or killed, `killed_hesta`, Nell yielded or `killed_nell_hale`, the two sleeper deeds of item 4, `by_hand` for a sleeper killed by the company's own blow, and the loss deed of item 5. The Godmother's death writes no `killed_` deed. The design fixes the ids; the rule is the list, not a count.
7. **The decision about Nell is the seats' at dawn**, with its reader in the same change: the first thing Wendford puts to the party on the next contract. Redraw: deck cards are gone (decision 0124). What stays is the decision with its typed effects and the vote, the human first (0062), and the company can outvote him (Stas 2026-12-12 17:28Z); own move on a card is gone. Whether the dawn decision is a drawn scene's or a pack scene's, and what makes Wendford's reader the one met first, are Lev's (§6 questions 2, 9 and 12).
8. Removed (Stas 2026-12-12 17:28Z): no level 3 pregens and no offer. Chapter 1 brings the company to level 3 (decision 0119); the exit pair's saved party is levelled by the engine's level-up.
9. **People and places as registry records:** Nell, Hesta, the Bald Hill brothers, the four sleepers (the fourth named, with her or his own record; the neighbour in fight 1 stays an unnamed Cultist), the Godmother (Nell, Col, Dunn and Gwyn are existing records in `worlds/wend/npcs.json` and are changed, not added); the Highsteads fold gate, the Bald Hill farm, the chamber under the oak. Bald Hill is a map place of its own since decision 0163 (2026-12-25), one mile from the Highsteads; the 2-mile path to the oak is unchanged, and the fight there is still this pack's scene.
10. **Arrival without a draw** (§10 answer 1; shelved here by the M13 scope §3): what the party meets on arriving at a place is certain where a deed makes it so, which is what makes item 7's reader certain to be met. Redraw: the design's answer (decision 0095, first eligible card in file order) was written for deck piles; under 0124 the Narrator's random draw by zone and moment stays and the piles become drawn scenes. Whether 0095 survives, or what replaces it, is Lev's (§6 question 12).
11. **Nell's age in older content:** four lines on main make her a child, and all four change so she is a young woman: "about eight" in the note of `the_fair_price` (*The Way Back*; `scenarios/the_way_back/deck/fenn.json` today, a drawn scene after Cards become scenes) and in `notes` of `nell_hale` in `worlds/wend/npcs.json`; "A small girl in a brown school dress … with a slate" in her `look`; «Девочка в коричневом школьном платье … с грифельной доской» in her `look_ru`. Her `notes` also say "a year on she is the one who moves"; that line is rewritten to the pack's season. Zoya reads that PR, and Vera reads the two `look` lines.

## 3. Out

- XP, level-up and the roster between runs: built in Milestone 9 (API-44, API-45, ENG-31, CHR-12).
- The other six inputs the M13 scope §3 shelved to "Arachas plus glue". They stay on the shelf for the Mill plus glue or a later scope: errand quests; fronts and clocks (the deadline here is "tonight", in prose); witnesses and the attitude step; more of `saw` than main has; carrier C; Snitt's fate after Scene 4 and the promise to him (this pack reads `snitt_yielded` and decides nothing more about him).
- MAP-13 (the Mill's goblins yield): its own backlog row, not part of this pack, and still due before it (`tasks/backlog/MAP-13.md`); §7 keeps it in the order.
- What Gritch said about the Hollow King, and the lit barrows: the pack explains neither. Zoya's board row is answered by keeping both as rumour.
- A hazard that applies a condition outside a fight, a new surrender kind, an attackable web outside the Giant Spider's stat block.
- Travel draws inside the pack. The road leads in (its drawn scenes, 0124).
- The Hollow King as a fact. Nobody in the pack confirms him.
- The Dyke, the salt flats, the Snake, the border, Cork Island, Midwend.
- Allies in the pack's fights (allies join only a road fight with a wagon).
- Any item that is not in the SRD.
- Restrained as a condition: ENG-53, in the SRD bestiary (Stas 2026-12-12 07:45Z). This scope needs it on `master` and pinned before the Giant Spider's PR; it does not build it.
- «Камень A»'s farm deed: off the road to v1.0 (Stas 2026-12-11 18:18Z). A fifth farm state is a later line once that quest exists.
- Deck files, the card bench and `pack:check` (decision 0124; `pack:check` was dropped 2026-12-11 and its rows became load refusals). They are still in `package.json` on main and leave with the TypeScript at CON-56; no row here is built on them.

## 4. Exit criterion

Each row names its lowest layer (decision 0080). Rows 1, 4 and 8 were restated on 2026-12-12 for decision 0124; rows 3, 5, 6, 7 and 9 were changed for the redraw (§11). After Stas's answers of the same day, row 7 is removed (its number is kept), row 9 is restated and rows 12 and 13 are added.

1. The pack `the_godmother` loads on the Rust table with none of the table's load refusals (0124), and its slot and adventure id are equal: test, no model.
2. Scripted fixtures, no model: each fight's surrender condition fires; fight 2 once with every sleeper cut loose, once with one left, and once ended by surrender in round 2 with no sleeper lost, each writing its deed; fight 2 with the signal fire lit and not lit, the two extra spiders arriving in round 3 only when lit.
3. One scripted case per deed id listed in §2 item 2: what the scene opens with (a person there or not, a spawn, a surprise, a line handed to the Narrator) is what the deed selects, and with no deed the scene still plays: test, no model.
4. Split, because the pair ends before a next contract:
   - (a) the dawn decision writes its deed, and on the next contract Wendford's first business is the reader of that deed: test, no model;
   - (b) the decision with a live Narrator and seats, the human voting first: a live run smaller than the exit run, on scene 6;
   - (c) the reader's words at Wendford: a live run smaller than the exit run.
   The card bench that held this row is gone (0124); the Rust table has no small-run command on main today, so the design names the one (b) and (c) use (§6 question 13).
5. Before either merges, Vera reads scene 6's prose where a child does not wake, and the first line that tells a player the web holds them. Restrained's own seat words are ENG-53's and the bestiary's; this row reads only the web's.
6. One pair on one build (decision 0043), all AI first, then Stas, who plays his half only after the all-AI half on the same build has passed: each plays scenes 1 to 6 in 120 minutes or less on the Rust table; the roll audit and leak scan pass (`nat20-dev audit`); Dina's check is run and her flags are read (decision 0110: highlights, never a gate): full run. Both halves start from a saved party (`--roster`, table #715, open) and a world memory that hold at least one Mill deed and one road deed, and each transcript shows a scene reading one of them.
7. Removed with §2 item 8 (Stas 2026-12-12 17:28Z).
8. Each deed the pack writes has a reader (§2 item 6), and each person and place of item 9 has a registry record: test, no model, as a load refusal or a test over the pack's files (which one is Lev's, §6 question 14).
9. Core tests in `core/tests/`, one per clause, against each SRD block: the four monsters; Recharge (dice), with the Web recharging only on its roll; the Web laying Restrained (ENG-53's condition) and the web destroyed as its block says; monster spellcasting with the Fanatic's uses per day; forced action with Command's commands; Spiritual Weapon as an effect with a position, not a creature: core test. Light and Thaumaturgy are tested where the own-hero milestone builds the narrated-spell shell; this row checks only that the Fanatic's block lists them.
10. In Stas's half, the human's character writes one deed in scenes 1 to 4 and hears it read back in scene 5 or 6 (the M13 design's §12 item 6). Lev's `trace` of that run shows where: full run, read by a person.
11. Nell's record and the `the_fair_price` note hold none of the whole word "eight" or the stems "girl", «девочк» or "a year on", case ignored, and her `look` says "young woman": test on those two entries, no model.
12. The guarantee of §2 item 4: a scripted fight 2, a level 3 party of four that also fights, ends with every sleeper alive and `all_sleepers_woke` written: test, no model.
13. A lost fight writes the loss deed, and the pack is closed in that world: it is not offered again, and the next contract's Wendford holds the deed: test, no model.

## 5. Reads already made

- **Lev** (design and play read of the concept, 2026-11-16): the spine holds; version 1 was written against a repo that no longer existed and three of its five choices did not come back to the player. His 15 findings are in the approved list.
- **Zoya** (continuity read, 2026-11-16): the spine works; five foundations were wrong (the Mill's deeds, Nell's age, the Hollow King as fact, the free fate of the children, the map's 12 miles). Her board of paid and unpaid setups is in the approved list.
- No Vera read: there is no player-facing line yet.
- Since (2026-11-24): the design of that date held Zoya's board check and Vera's read of its five lines (git history, table #492). Since 2026-12-12 the redrawn design's §17 holds both again, on its seven lines.

## 6. Questions for the system design (Lev, decision 0069)

Redraw note (2026-12-12): questions 1, 2, 5, 6, 7, 9, 10 and 12 are restated in today's terms; 13 to 16 are new. The design's answers of 2026-11-24 (its §3) stand until Lev's redraw.

1. Rule 1: what a scene that reads a deed adds to the wire, now that a scene is one text file the Narrator stands (0115) and only the place, the people, the deeds and a drawn scene's draw and decision stay data. Where the reads live, and how the engine, not the Narrator, says which held.
2. The promise in scene 4: a deed is never on the DM's word alone, so its carrier is a check outcome or a decision the seats vote on (0124: the vote stays, own move goes). Which.
3. Sleepers: objects in the fight, creatures that cannot act, or a count beside the fight. What "cut loose" costs in actions, and when a sleeper is lost (a round, or the Godmother reaching it), under §2 item 4's constraint and guarantee. Rule 3: what a player view shows of a cocoon.
4. Whether fight 2's round-3 arrival can be gated by a flag, and whether `standing_at_most` can watch the Godmother while Nell is the one who yields.
5. The Web in core, on Restrained from ENG-53: registry JSON or code; how Recharge (dice) is rolled and logged with a roll id (Rule 4); how the web is destroyed. Monster spellcasting and forced action: registry JSON or code, and what a player sees when Command takes a turn (Rule 3).
6. The Bald Hill farm's states (both brothers alive, Col dead, Dunn dead, both dead): how many are prose only. Four; "the family gone" was «Камень A»'s, which is out (§3).
7. Closed: §2 item 8 is removed (Stas 2026-12-12 17:28Z).
8. Which records outlive the contract.
9. Nell after the pack, in older content. Dead: a scene with a dead person among its people is never drawn (rule A8, as cards had it), so the design either takes her out of `the_fair_price`'s people or names the lost scene as the deed's consequence. Alive: what her record (`monster`, `attitude`) and `the_fair_price` become on each outcome of the dawn decision, so she is not back at the well as if nothing happened.
10. The roster for the exit pair: a saved party on the Rust table (`--roster`, table #715, open) from an earlier run on the exit build, or a committed fixture roster, levelled to 3 by the engine's level-up (Stas 2026-12-12 17:53Z).
11. Fight 2 always happens once the party enters the chamber, or the sleeper deed has a writer for the endings without it: the party falling, the party leaving.
12. Arrival without a draw (§2 item 10), under 0124: whether 0095's file order holds for drawn scenes, or what else makes a deed's reader the first thing met at a place; what it replaces in the Narrator's draw by zone and moment; which places have real competitors.
13. The layers for exit rows 4b and 4c: which command on the Rust table plays one scene or a few with a live Narrator (`play:scene` and `play:card` are TypeScript and leave at CON-56; `nat20-dev play` plays a whole adventure).
14. The two old `pack:check` rows (exit rows 1 and 8): which checks are load refusals on the Rust table and which are a test over the pack's files.
15. Decisions 0095, 0096 and 0097 are Proposed and were written for deck cards. Which stand, which are superseded by 0124 and 0115, and what replaces 0096's card in a site pack for the promise (scene 4) and the dawn (scene 6).
16. Where the Narrator's fight terms (0115: surprise, surrender, early ends sent before Initiative) leave the sleepers' count (§2 item 4) and the round-3 spawn: data the engine holds, or terms the Narrator sends.

## 7. Cost and order

Not priced (2026-12-12). No dollars, review hours or days until Lev's redraw names its PR list: decisions 0115 and 0124 change the design's PRs 7, 8, 9, 13 and 14, and no Rust-table PR has been priced against the port yet. The November table is replaced by this recount, by kind; it is a count, not a bid.

| Field | Count, 2026-12-12 |
| --- | --- |
| Docs PRs for Stas | 2: this redraw with Lev's design redraw in one PR (0095 to 0097 settled, §6 question 15), and the rows. The first scope and design were table #492, merged 2026-12-03 |
| Core PRs (fork) | 4 to 5: Recharge (dice) with the Giant Spider and its Web; monster spellcasting with the Cultist Fanatic; forced action with Command; Spiritual Weapon as an effect with a position (Stas 2026-12-12 17:53Z); the Cultist and the Giant Wolf Spider ride in one of these or in a data PR of their own. Not counted: ENG-53, Restrained (the bestiary's); the narrated-spell shell for Light and Thaumaturgy (the own-hero milestone's) |
| Pin PRs | 1 to 4: one per core PR, or one after the last |
| Table PRs (Rust, after the cutover) | 7 to 8: scene reads; the dawn decision and the promise (one PR: a decision in a pack scene is not on main, decision 0131); the held count with the loss deed and the closed pack; Wendford's reader met first (0 if the draw already allows it); the slot rename with Nell's age; the pack; the Wendford reader's content; the exit record. The pregens and offer PR is gone (§2 item 8) |
| PRs in all | 14 to 19, against 13 to 19 in this redraw's first pass, the scope's first 11 to 14 and the design's 15 |
| Exit runs | one pair, AI half first. The last pairs cost 18 to 22 USD on API keys; play now runs on the ChatGPT subscription (decision 0105), so the cost to price is subscription windows, not dollars. The saved party, levelled to 3 by the engine, must hold Mill and road deeds; that may need one more all-AI run first (§6 question 10) |
| Stas at the table | one half, up to 120 minutes: the longest human half so far |
| Order inside | ENG-53 merged and pinned; core PRs (the Fanatic whole only once the own-hero milestone's narrated-spell shell is on main); pin; then, after the cutover, MAP-13 and the registries' records before the pack; scene reads, the held count and the decision before the pack; the pack; Wendford's reader; the exit pair |

Work that can start now, with no table code: Lev's design redraw, Zoya's quest brief and problem blocks, and the core PRs, of which only the first waits on ENG-53 on `master`. Work that waits: the Fanatic's Light and Thaumaturgy (the narrated-spell shell); every table PR (the cutover, CON-55 and CON-56), registry records (the registries milestone), the pack (MAP-13).

## 8. Rows

None until this scope and the system design are both accepted.

## 9. Questions for Stas

1. **What "plus glue" means here.** This scope takes one shelved input, "a scene reads a deed", and leaves the other seven on the shelf (§3 lists them). One of them you placed here on purpose: "arrival without a draw" was to be decided in this scope (M13 scope §3, your 23:40Z). A yes moves that decision on once more. Recommended: yes; each one the player would not feel delays the pair.
2. **XP.** After your approval of seven creatures and one Fanatic the pack gives 1425 XP, about 356 a character in a party of four; fight 1 is just under the Low budget. Options: (a) keep; (b, chosen: §10 answer 2) a second Giant Spider in fight 2 (the pack's fourth), 1050 XP there, 1625 XP in all, eight creatures. Recommended: (a) until a run shows fight 2 is short.
3. **The design may start now**, ahead of «Камень A», because it needs no code and no merged quest. Recommended: yes, as soon as you say so; it is one review of yours.
4. **The exit is a pair**, with your half up to two hours. Recommended: yes; this is the pack that owes you a deed you made and met.
5. **Rule 7 and a third-party CC-BY source.** Rule 7 lists SRD, Foundry fields, 5e-bits and our own text. This pack takes a plot skeleton and one name from a CC-BY 4.0 adventure, with attribution. Options: (a) a short decision record and one line in Rule 7 that allows a CC-BY 4.0 work's ideas and names with attribution, never its text or art; (b) rename the spider and keep only the plot outline (missing children, a cult, a lair), which is an idea and not protected, with no attribution and no rule change; that also renames the pack id, the `pack_slot` and comment of `barrow_oak` in `worlds/wend/map.json`, this file, the roadmap row, the assertion in `crates/nat20-world/tests/worlds.rs` and the open task files that name Arachas (`tasks/backlog/MAP-13.md`, `tasks/m13-dramaturg-mechanism/MAP-20.md`); accepted decisions and frozen records keep the old name. Recommended: (a); the licence page was checked on 2026-11-14 and the name is the quest's hook.

## 10. Decided by Stas (2026-11-23 21:10Z, project chat)

1. «прибытие и вытягивание»: arrival without a draw is in, beside "a scene reads a deed" (§2 item 10). The other six shelved inputs stay on the shelf.
2. A fourth Giant Spider: fight 2 is 1050 XP and eight creatures; the pack gives 1625 XP, about 406 a character in a party of four.
3. The design starts now, ahead of «Камень A».
4. The exit is a pair; Stas's half is up to two hours.
5. «Нет не записать»: no decision record and no Rule 7 line; the spider is renamed. Her nickname and the pack's name are «Крёстная» / the Godmother (Stas, 21:14Z); her true name is Арахта / Arachta (Stas, 21:44Z, after first picking Arachel). One lore line is owed: hill children are given a godmother at their naming.

## 11. Redraw of 2026-12-12 (Proposed)

Stas, 2026-12-12 08:21Z, roadmap thread: «Ok for all recommendation», to six recommendations; number 3 was "give Lev and Yan the Godmother's design and scope to redraw: Restrained out, forced action in". That is his agreement to change this scope (`docs/scope/` changes only with it). §9 and §10 above stay as he answered them in November.

### 11.1 What changed

- **Header:** the order is the roadmap's of 2026-12-12 (Chapter 1; waits on MAP-13, the registries, the cutover); the November order is history.
- **§2 item 2:** «Камень A»'s farm deed is not read (off the road, Stas 2026-12-11 18:18Z); the need is restated for text scenes (0115).
- **§2 item 3:** Restrained leaves for ENG-53 and becomes a dependency; Recharge (dice), monster spellcasting and forced action come in, each with the creature that needs it, checked on fork `master` 8e7a26e.
- **§2 items 7 and 10:** deck cards are gone (0124); the dawn decision and Wendford's reader are needs, and their carriers are Lev's.
- **§2 item 8:** waits on question 1 below.
- **§2 item 11:** the lines quoted as they read on main today.
- **§3:** Restrained, «Камень A»'s deed, and the deck, the card bench and `pack:check` are out.
- **§4:** rows 1 and 8 are restated without `pack:check`; row 4 is split, without the card bench; row 6 runs on the Rust table with Dina's flags read, not a gate, and Stas plays after the all-AI half passes; row 7 waits on question 1; row 9 tests the three new rules; row 3 drops «Камень A».
- **§6:** questions 1, 2, 5, 6, 7, 9, 10 and 12 are restated; 13 to 16 are new.
- **§7:** a recount by kind; not priced.

Answer pass, 2026-12-12 evening (Stas 17:28Z and 17:53Z, §11.3):

- **Header and §7:** *The Way Back* sits on the Chapter 1 road before this pack; Chapter 1 brings the company to level 3 (0119).
- **§1:** the goal names the company's vote at dawn, which can outvote the human, and the question of the children whose families could not feed them.
- **§2:** item 1 takes the true name Thrum; item 3 builds Spiritual Weapon and depends on the narrated-spell shell; item 4 gains the guarantee; item 5 gains the loss deed and the closed pack; item 6 gains `by_hand` and the loss deed; item 8 is removed; item 9 gains the Godmother and a named fourth sleeper.
- **§4:** row 7 removed; row 9 restated; rows 12 (every sleeper alive) and 13 (loss deed, closed pack) added.
- **§6:** question 7 closed; questions 3 and 10 follow.
- **§7:** one more core PR, the pregens PR gone, the dawn decision counted as one PR.
- The true name changed on 2026-12-12 from Арахта / Arachta to Трум / Thrum (Stas 17:53Z); §10 answer 5 keeps the November name as history, and his rule "starts with Арах" is lifted.

### 11.2 Scope litmus

Phrases a player would type at this table, and whether play gets better:

1. "I cut the boy out of the web." **Better:** a turn spent on the web keeps a child, and a turn not spent loses one by the round.
2. "Hesta, tell us the way in and your brother walks away." **Better:** the promise is a deed that dawn reads.
3. "She goes back to her uncle." (at dawn) **Better:** the vote writes the deed, and Wendford meets it on the next contract.
4. "Didn't we see you at the well, doing sums?" **Better only where a read holds** (one of Nell's four deeds) and is told; the same as today otherwise.
5. "I hit the big spider." **The same:** an attack.
6. "What, I just drop my sword?" **Worse for the human:** Command takes his turn. The design's risk count of turns the human lost (§14) is the measure.

Three better of six: not a question for Stas (decision 0109 design §16 question 13).

### 11.3 Answered by Stas, 2026-12-12

1. **The level 3 pregens and the offer (§2 item 8, exit row 7):** (b), removed and never offered (17:28Z). Chapter 1 brings the company to level 3 (decision 0119); the exit pair's saved party is levelled by the engine's level-up.
2. **The Cultist Fanatic's spells that need another box:** she ships with her whole list (17:53Z). Spiritual Weapon is built in this scope as an effect with a position (2024 rules: a force, not a creature), one more core PR, not waiting for Summons. Light and Thaumaturgy ride the narrated-spell shell built in the own-hero milestone, which comes before this pack and is now a dependency; no separate work. Not verified here: the Fanatic's SRD 5.2.1 block, which is not in either repo.

Answered in the same pass, from the design's questions: keep the vote, the human can be outvoted, reword the goal (17:28Z); *The Way Back* is on the Chapter 1 road before this pack (17:28Z); the true name is Thrum / Трум (17:53Z); a lost fight writes a loss deed and closes the pack in that world (17:53Z); "ok" to the design's list, with one exception in his words, «должен быть шанс пройти без гибели спящих» (17:53Z); and his question for the dawn, «Что мы будем делать с детьми, когда чудовище умрёт?» (17:48Z).

### 11.4 Amendments (proposed; rules silent, followed here)

- A scope redrawn after its merge keeps its answered questions as written and adds a dated section, and its status returns to Proposed until Stas's `/lgtm`. Why: the record of what he answered must survive the redraw.
- A rule that another box's task carries (ENG-53) leaves this scope's In and becomes a dependency; the trait that lays it stays here. Why: one place per rule, as ENG-53's own note says.

### 11.5 Where the design still differs (after Stas's answers were folded in, 2026-12-12)

The design is the later word; these are for Yan's next pass and change nothing Stas decided.

- "Every table PR waits on the cutover" (header) is too wide: contract and server PRs need not wait (design §13).
- §7 counts 14 to 19 PRs by kind; the design's list (§13) is the one to price.
- Exit rows are numbered apart: this scope's rows 12 and 13 (every sleeper alive; the loss deed and the closed pack) are the design's row 12 and its loss rows (design §15).
- The count that kills sleepers starts at the end of round 4 in the design, not round 3: Lev's arithmetic for Stas's guarantee (design §6 rule 13).
- §2 item 6 lists one loss deed, as Stas worded it; the design writes one per fight (`fell_on_bald_hill`, `fell_under_the_oak`), either of which closes the pack.
- The design proposes a seventh scene for the children's decision at dawn (design §5.3, §16 item 1); this scope says six until Stas answers it.
- Litmus phrase 6: Vera's third read accepts the taken turn ("honest, and once"; design §17.7).

### 11.6 Decisions of 2026-12-13 (Stas, "yes to all"; not yet drawn into the sections above)

Eight decisions, listed in full in the design's §0. What they move in this scope, to be folded when the design reopens after the prototype is read:

1. In: a way through the oak chamber with no fight (on `nell_doubts`), its outcome and its readers.
2. In: a seventh scene at the fold gate with its own vote, and a third count outcome when no sleeper woke.
3. In: a `certain` Wendford scene for the children's decision.
4. Changed: the engine takes a surrender when the header's condition holds; the header carries `yielded`.
5. Order: the chamber's geometry and the 200 seeded fights with no model are the first step of the build, and fight 2 is accepted on that table.
6. Before any of it: Zoya's literary prototype of the seven scenes, read whole by Vera. No rows until then.

The PR count of §11 is not recounted here.
