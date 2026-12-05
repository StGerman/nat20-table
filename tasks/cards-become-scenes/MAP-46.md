---
type: Task
id: MAP-46
title: "The proof: a text copy of the Mill yard played on terra, ten openings and three fights, and Zoya's read; it gates the conversion"
pri: P1
dest: Ours
size: S
state: done
area: "7. Maps and scenario (E7)"
---

Text scenes design §6 and §8, PR 3 (decision 0115). If text cannot hold the yard, the 50 cards are not converted this way: this row gates MAP-41 to MAP-44.

Done means:
- A text copy of the Mill yard (`s3_mill_yard`) beside the original, as design §3.2 writes it, with a creature list for its two stat blocks (`goblin_warrior`, `wolf`), played by `play:scene`.
- The original yard, the scripted Narrator and the three recorded fixture sets stay untouched.
- Design §6 row 2: ten openings on terra, each standing four `goblin_warrior` and three `wolf` at the named places before the opening is told.
- Design §6 row 3: three fights on terra; where a rolled check gave the party the ambush (or the bench set its flag) the goblins roll Initiative with Disadvantage, where none did nobody does; a goblin left alone can give up by the engine's condition.
- Design §6 row 5: Zoya reads the text yard against the JSON yard, quoted in the PR.
- The PR says pass or fail on rows 2 and 3; on a fail the conversion stops and Stas decides.

Check: rows 2 and 3: a live run smaller than a fight, then a live run of one scene, on Stas's ChatGPT plan through his Mac, terra only, never in parallel. Row 5: a person (Zoya).

Also read in the proof (from table #604's review): after `becomes`, whether the seat needs the person's card and face on the goblin that came to be Snitt, or the name is enough until Scene 4 stands him under his own id.

Waits on: MAP-45.

## Status

done. Stas accepted the surprise fail as is (2026-12-05 14:16Z): the conversion goes on, and an ambush held only by the scene's text and the prompt is sometimes lost. Built without a model (this PR, stacked on table #604): the text yard `scenarios/the_silent_mill/scenes/s3_mill_yard.md` beside the original, which the Mill does not list, so the Mill plays as before; `npm run play:text-yard` (not `play:scene`: the copy has to be built first), which copies the Mill under `runs/text-yard-pack/`, lists the yard by its id alone, gives the copy the two creature-list entries and format 2, and plays its yard with `play:scene`'s flags; `npm run play:text-yard -- read <run folder>…`, which reads rows 2 and 3 from a run's engine log and transcript and exits 1 on a fail. Zoya's read (row 5) is quoted in the PR; three of her wording changes are in the text.

Her main finding, open for Stas: the header's `when: surrender` rule names nobody, so the engine writes `snitt_yielded` for any creature that gives up, a wolf too; only the scene's sentence "a wolf never gives up" guards it, where the JSON yard counts the four goblins. The reader fails a run on it (`false_deed`). A typed guard would be a contract change and is not in this PR.

Runs (2026-12-05, terra, Stas's Mac, one at a time; table #605 lists each): row 2 PASS, 13 of 13 yard openings. Row 3: terms named right 13 of 13; a surrender taken live once (road + yard, `--seat ai`: the last goblin gave up, the engine wrote `snitt_yielded`, Snitt was questioned and let go; audit 90 of 90 rolls cited). FAIL on surprise: in the one run whose road scouting set `party_ambushes`, the Narrator started the yard fight with nobody surprised. The flag reaches the Narrator only through `get_state`, which it did not call. Stas decided to accept it (above).

Written 2026-12-04 from `docs/design/text-scenes-design.md` §8 (table #599, decision 0115), after Stas answered its §9 questions (2026-12-04 22:46Z). Price 10 to 14 USD of thread time, uncalibrated for opening-only runs; runs on ChatGPT Plus, 13 runs one after another, about 1 to 1.5 h at his Mac with 0.3 to 0.5 h of his hands; Stas's review 0.3 to 0.5 h. A fail here costs one evening and stops 82 to 113 USD of conversion (MAP-41 to MAP-44) before it is spent. Lands only after table #599 merges.
