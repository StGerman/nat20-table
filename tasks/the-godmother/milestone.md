---
type: Milestone
title: "The Godmother («Крёстная»)"
description: "Chapter 1's last pack: the lair under the Barrow Oak, seven scenes, two fights, a second way with no fight, and the road that remembers what the company did there; no number until Stas gives one"
state: open
---

# Goal

Chapter 1's last pack, after The Way Back on the Chapter 1 road. A company with a history in Wend walks into scenes that know it, finds the missing Highsteads children in the Godmother's web, and decides at dawn what happens to Nell Hale and to the children. The player should find out for themselves that before the spider the godmothers really saved children: the old custom is true, and what went wrong is new. Scope `docs/scope/the-godmother-scope.md`, design `docs/design/the-godmother-system-design.md`, reference text `docs/design/the-godmother-prototype.md` (table #721, merged 2026-12-13 on Stas's `/lgtm`).

# Waits on

- Core: Recharge (ENG-62) and the Giant Spider with its Web (MON-24) in `tasks/srd-bestiary/` (design §13 C1; the Giant Wolf Spider is on `master`, MON-13; the Cultist is MON-15). Restrained is done (ENG-53). Light and Thaumaturgy on the narrated-spell shell (ENG-55, done 2026-12-12).
- The cutover (CON-55, partial) for every row in `crates/nat20-table` and the devkit; saved parties (`--roster`, table #715).
- Cards become scenes: API-64, ENG-52, MAP-41, MAP-42 (all todo). MAP-13 and the registries milestone.
- Tier 1 in the world, since decision 0157 (2026-12-25): CON-83 waits on the driven turn (AGT-199, through ENG-93, API-99 and CON-124), G0's re-run on CON-124.
- G0 (ENG-67) gates the content rows: Stas reads its table and accepts fight 2's shape (Stas, 2026-12-13: rows «with the 200 seeded fights as the first step»).

# Exit criterion

Scope §4 rows keep their numbers (7 is removed); design §15's N-rows are numbered 13 + N. Where §15 refines a scope row, the refinement is part of that row. Each row names its lowest layer (decision 0080).

1. The pack loads on the Rust table with no load refusal; slot and adventure id are equal: test, no model.
2. Scripted fixtures: each surrender condition fires; fight 2 with every sleeper cut loose, with one left, and ended by surrender in round 2 with none lost; the round-3 arrival only when the fire was lit. With the arrival, a surrender leaves no hostile standing and Spiritual Weapon ends with the fight; one scene 5 header counts three sleepers without `went_round` and four with it; a `held` naming a creature not placed is refused: test, no model.
3. One scripted case per deed the pack reads (scope §2 item 2): test, no model.
4. (a) A pack scene's decision writes its deed in a site session, and at the next contract's Wendford arrival its `certain` reader loads: test, no model. (b) The dawn decision with live seats, the human first, and (c) the reader's words at Wendford, on `nat20-dev play --scene`: a live run smaller than the exit run.
5. Vera reads scene 6's prose where a child does not wake and the web's first line: a person.
6. One pair on one build (decision 0043), all AI first, then Stas only after that half passed; scenes 1 to 7 in 120 minutes or less each (the scope says 1 to 6; seven since 2026-12-13); audit and leak scan pass; Dina's check run and read; both from a saved party and a world with a Mill deed and a road deed, each transcript showing a scene read: full run.
7. Removed (Stas, 2026-12-12).
8. Each deed the pack writes has a reader; each person and place has a registry record: test, no model.
9. Core tests per clause: the four monsters, Recharge (dice), the Web and Restrained, monster spellcasting with uses per day, Command's compelled turn word by word, Spiritual Weapon clause by clause as an effect: core test, no model.
10. The human's handle is in the `by` of a deed written by a check he rolled himself (scene 1's on Hesta, or the check under scene 4's promise): full run, read from the log.
11. Nell's record and the `the_fair_price` note hold none of "eight", "girl", «девочк», "a year on"; her `look` says "young woman": test, no model.
12. The guarantee: fight 2 scripted on the exit build, four sleepers, round-3 arrival, Spiritual Weapon on, policy "two cut, two fight; a webbed character cuts itself out first": party stands, no `held_lost`, `all_sleepers_woke`; over 200 seeds the policy keeps every sleeper in at least half: test, no model.
13. A lost fight writes the loss deed and closes the pack in that world: test, no model.
14. (N1, changed 2026-12-25 by decision 0157) Command's turn is a compelled turn: `legal_actions` empty for the owner, the word's options in the DM's view, the Narrator picks and the engine resolves, no seat model called: test, no model.
15. (N2) Fight 2's stake line is told before the first `held_lost`, or none is lost: full run, read from the log.
16. (N3) Reads told against reads held, turns lost to Command and Hold Person, per half: full run, reported, not a gate.
17. (N4) A count death writes no `killed_` deed; a party blow writes `by_hand` with that member in `by`; the holder's death writes no deed: test, no model.
18. (N5) `end_adventure` refused while the dawn decision is open, accepted after the vote, and with `none` when Nell is dead: test, no model.
19. (N6) The `certain` reader loads at the arrival before a due `soon` entry: test, no model.
20. (N7) Any two deeds of one slot make exactly one read hold: test, no model.
21. (N8) A lost fight writes `on_loss` and no sleeper outcome; a new session is refused with `pack_closed`; the next Wendford arrival loads the loss reader; a won fight writes what main writes: test, no model.
22. (N9) At `held_lost` the seat prints one loss line and no second line for the death; both events logged in order; no cut offered on that web after: test, no model.
23. (N10) `from_round` below the number held is a load refusal: test, no model.
24. (N11) A pack with no `reads` (the Mill) loads beside this one: test, no model.
25. (N12) No line of the dawn says the children's trouble is over: a person (Zoya's read, Vera's read of a dawn sample).
26. (N13) On every win the children's decision is put before `end_adventure`; each of its deeds has a reader: test, no model.
27. (N14) A header's surrender condition is taken by the engine with no `surrender` from the Narrator; the Mill yard plays as on main: test, no model.
28. (N15) The saved world after a lost fight holds the loss deed; a later session from it is refused with `pack_closed`: test, no model.
29. (N16) `load_scene` of a gated scene is refused with `scene_gated` and the table loads the next scene whose gate holds; the pack under five worlds loads the right scenes in order: test, no model.
30. (N17) The second way: `carried_them_out`, no `start_fight` under the oak, Osric's then scene 7's decision before `end_adventure`; after the second choice fight 2 has no `held`: test, no model.
31. (N18) `held_stirs` at the end of round `from_round` minus 1 naming the next to die, every party participant has a turn before it, again on a cut; no player view carries a round or an order: test, no model.
32. (N19) Every held dead at the win writes `no_sleeper_woke` and scene 7's second file loads; one of several writes `a_sleeper_did_not_wake`: test, no model.
33. (N20) Nell alive at the Godmother's fall: the engine takes the surrender, `nell_yielded`; Nell dead: `roots_to_the_end`: test, no model.
34. (N21) G0's table of 200 seeded fights exists before the pack PR opens, and Stas accepted fight 2's shape on it: test, no model, for the table; a person, Stas, for the reading.
35. (N22) Each deed of scene 7, `no_sleeper_woke` and `carried_them_out` has a `certain` Wendford reader that loads at the first arrival with no older eligible `certain` deed: test, no model (design §16 item 4 open).
36. (N23) After a loss under the oak the still-held are dead in the saved world and the freed are not; after Bald Hill nobody is marked: test, no model.
37. (N24) The first company after a loss hears the loss reader in full; a later company one line: test, no model.
38. (N25) Scene 6's vote rule on screen before the human chooses; the warning reads as a chance; the loss line reads as a death: a person (Vera, scenes 5 to 7, at the exit).

# Tasks

Build order. One row per design §13 PR, except T2, split into four (server `held`, the loss deed, the engine's surrender, the table half). C1 is carried by ENG-62 and MON-24 in the bestiary; D1 is table #721; D2 is the PR that files these rows.

- Gate: ENG-67 G0, 200 seeded fights of fight 2. Before it: ENG-69, the Giant Spider's Climb Speed and Spider Climb (core).
- Core (fork): ENG-64 monster spellcasting and the Cultist Fanatic (C2); ENG-65 the Compelled effect for one turn, and Command (C3, decision 0157); ENG-66 Spiritual Weapon as an effect (C4), built by Summons after ENG-121 (`tasks/summons/`).
- Pin: API-72 (P).
- Wire and server: API-73 scene reads and the scene gate (T1a); API-75 `held`, the warning, `by_hand` (T2); API-67 `on_loss`, `closed_by`, `pack_closed` (T2, moved from the backlog); API-76 the engine takes the surrender, `yielded` (T2); API-74 reads on a drawn scene (T1c); API-77 `certain` at an arrival (T4).
- Table (after CON-55): AGT-172 header reader and the gate walk (T1b); AGT-173 T2's table half; AGT-174 a decision in a pack scene (T3); CON-83 the seat lines (T5); CON-84 `play --scene` (T6).
- Content: MAP-53 slot rename, Nell's age, the lore line (T7); MAP-54 the pack and its Wendford readers (T8); MAP-55 The Way Back's reads (T9).
- Exit: AGT-175 Dina's `read_untold`, the counts, the exit pair (T10).

20 rows, 20 PRs ahead (the pin counted once), 0 done.

# Status

open, no number. Filed 2026-12-13 by Yan from design §13 and §15 on Stas's yes of 2026-12-13 to rows after the folding pass, "with the 200 seeded fights as the first step". Can start now: MAP-53 (T7), API-73 (T1a). Open for Stas: design §16 items 3 to 7; each row that touches one names it.
