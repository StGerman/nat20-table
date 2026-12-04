---
type: Task
id: CON-37
title: "The 4a exit: the Mill's scenes 1 and 3 from the iPhone"
pri: P1
dest: Ours
size: S
state: done
---

The 4a brief §1 and §7 step 7. Milestone 6's exit of *The Silent Mill*, scene 1 then scene 3, played to its end. The table server runs on Stas's Mac with no ChatGPT token. The iPhone app is the human's seat and the relay for every model call (the Narrator, the AI players, the describer and the suggester), and the Mac app is not running. Locking the phone mid-scene pauses the table (moved to CON-36's check on 2026-12-04, when Stas closed this row without it). The audit passes, and there is no token in the run folder or on either wire. The run folder is copied to the project files and uploaded to nat20-runs, as every run is.

Depends on: CON-34, CON-35, CON-36.

Check: new scope §4 row 17, a person (Stas plays it, about 35 minutes), with the audit over the run folder.

## Status

done 2026-12-04, closed by Stas («Закрывай CON-37», 14:38Z) on run `full-2026-12-04T14-09-58-920Z` (nat20-runs; a copy in the project files under `engine/siwc/runs/`), build 849c584, clean, `npm run play:phone -- --scenes s1_village_green,s3_mill_yard`. Scene 1, then Scene 3 to the goblins' surrender, in 23.5 minutes; Scene 2 passed over and the run stopped before Scene 4, as the scene list asks. Every call went over the relay from Stas's iPhone: with `--seat-lan` the table opens every session on the relay (`driver.ts`), and it waited for the phone before the first call. The audit passed (77 rolls, all cited, 0 problems), the leak scan found nothing, and a search of the run folder for a token, `Bearer` or a refresh token found nothing (by hand: CON-34's scan is still owed). Not seen in this run: a locked phone pausing the table, because the table never waited for the phone after the first call; Stas closed the row without it, and it stays in CON-36.

Written 2026-11-28 from decision 0105.
