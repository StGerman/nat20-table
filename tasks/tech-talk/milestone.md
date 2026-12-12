---
type: Milestone
title: "Tech talk demo (not held)"
description: "A short, stable live demo for Stas's tech talk, a recorded fallback, a readable view of the roll audit, and a way for engineers in the room to play it without Rust"
state: closed
---

# Exit criterion

Each row with its lowest layer (decision 0080):

1. A clean checkout with no Rust toolchain plays a scripted scene to its end screen, audit included, on the engine binaries of a GitHub Release: test, no model (CON-19, its CI job on macOS arm64)
2. `npm run audit:show <run>` prints each cited roll beside the engine's log entry for it, on a committed run fixture: test, no model (AGT-135)
3. A `--lang ru` run shows no English line on its end screen: test, no model (AGT-136); Vera reads the new lines: a person (fallback)
4. AGT-134 holds on Stas's Mac: in one traced `play:unattended` run on the stage SHA, no fresh session's second call writes more than 20k tokens to the cache (the card bench has only the narrator live, so it adds nothing; Stas, 2026-11-20); its screen recording is row 5's recorded full run: a live run, then a person
5. Three rehearsals of the stage segment (`play:card --card night_wolves --pack scenarios/fair_in_wend --roster allies --fight --rides tam --seat ink --lang ru`) and one recorded full run, on the stage SHA: a person
6. A dress rehearsal the day before the talk on the stage machine and screen, with the recording ready offline: a person

# Tasks

CON-19, AGT-135, AGT-136. Rows 4 to 6 are Stas's at his Mac and have no task file.

# Closed

closed 2026-12-12, not held. Stas, in the thread "Plan the road to v1.0", 08:21Z: «Ok for all recommendation», to six asks; ask 6 was whether to close the tech talk as not held or give it a date (its launch command is broken by the cutover), recommendation close. Rows 4 to 6 were never played. CON-19, AGT-135 and AGT-136 are done and stay done. The core pin freeze in the Status below ended when the pin moved (table #706). The Status section below is the record as it stood while the milestone was open; it is left untouched because open table #713 edits it.

# Status

open. The talk moved from 2026-12-02 to December with no date; Stas picks it (2026-11-21 08:36Z, project chat). Whether the core pin freeze below still holds waits on him. List agreed by Stas 2026-11-19 21:39Z («Дил») in the thread "Pick tasks for the Dec 2 tech talk demo", on a tender by Yan: build PRs 30 to 36 USD, runs 24 to 30 USD, Stas about 4 h. AGT-119 went back to the backlog the same day: the loop asks after a night in a scripted walk, and the stage segment never reaches a morning prompt. Not in it: AGT-133, AGT-118, AGT-128, MAP-16, MAP-27, Камень A code, any core pin bump. The stage plays a named SHA; the core pin stays a17ac1f until after the talk. Since CON-55 (2026-12-12) main plays on the Rust table (`nat20-dev play`; the npm play commands are gone), which plays English only and has no card bench: rows 3 and 5 play the TS table at the stage SHA (the `play-*` tag) or as `node --experimental-strip-types --no-warnings game/src/play/card.ts …` until CON-56. A DMG for people who never used Terminal is out: it waits on Anthropic's answer about sign-in (Friends and Family D1) and comes after the talk.
