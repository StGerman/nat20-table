---
type: Task
id: MAP-71
title: "«Жёлтый флаг» (The Yellow Flag): the quarantine yard and the beast ship"
pri: P1
dest: Ours
size: L
state: done
---

Twelve exotic beasts in core have no home.

Done: the hold as first scene, reached by boat as a scene change with no Water rule; its twelve caged beasts two a visit by `stands`, over at least two scenes, since one scene names at most six kinds (rule V1); the keeper's child; three pack tests read by Zoya off one all-AI run, start to end (exit row 6). The wyrmling eggs and the Mouther come with MAP-75, the clerk's Eyes of Charming with MAP-73, Lora with MAP-86. Each studio PR quotes Zoya's board check and Vera's read of its first player text, writes at least two deeds a piece with their readers, and does not raise the count "owed a reader". It closes when table main's `content.lock` holds it and its `waits_on` cells are cleared (design §13 PR 5).

Lowest layer (decision 0080): a test with no model (`pack load`, `pack deeds`, the coverage check) and a person (Zoya, Vera); exit rows 1 to 4; a live run, all AI, no Stas half (row 6).

## Status

done 2026-12-26. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 4 and 10 (table #906). Waits on nothing since 2026-12-26: DAT-14, API-98 and MAP-87 are done; the quest opens at `quarantine_yard` (decision 0163). It writes the deed the father and son read (scope, round 6; the arc's design). Landed 2026-12-26: the pack `the_yellow_flag` (studio #32), `content.lock` on it, the `waits_on` cells of its twelve beasts cleared, and Lora's from MAP-86, since she stands on the ship. The first live run (2026-12-26) opened its first two scenes a wake late: the Narrator was told the scene's beasts and not its people, had its opening refused for them, and ran past 30 s. The opening now names whoever is still to be placed, and has 60 s. The same run stood nine minutes in a scene whose ending was already recorded and over forty in the third, where the feed could not be bought: it stalled in the fourth at minute 107, still carrying feed money to a drawer out of reach. The scenes now say when they are over (studio #39 and #41), and the Narrator is told that a thing left over from an earlier scene keeps none open. Its clerk, mate and girl each stood as a weretiger with no coin, since the pack listed no stat block for them: `place_creature` now stands a person by the pack's `stat_block`, and `pack load` refuses a person of `here` without one. Two all-AI games on that build (table fb534412, nat20-runs 93cc7ae in English and bee4d55 in Russian) were played to the end in 21 minutes each: audit and leak scan clean, 2 and 4 small flags from Dina. Zoya read the three pack tests off them: the consequence on the young passes in both; the half-blind choice and the thing learned that goes out of date pass in the Russian game, while the English one has the first by half and not the second. Her three changes are in the text (studio #44): the bolt sounds only where there is one, the quay holds the count before the drawing and asks "Her or the line?" whatever light the company brings, and the clerk says what a name beside Lora's is for. No game has been played on the changed text yet. A person's purse is filled again in every scene: ENG-99.
