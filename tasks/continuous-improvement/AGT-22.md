---
type: Task
id: AGT-22
title: "Agent memory across runs and campaigns"
pri: P2
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
gate_was: N
---

After the demo: agent memory across runs and campaigns (Stas, 2026-10-23). At the end of a run, save each AI character's notes and the DM's remembered facts (decision 0034) with the party; load them into the next run's sessions, so characters and the DM remember earlier adventures. Needs campaign saving (out of scope for the demo, scope §1; North Star question 6). Decide what carries over (per character, per pack, the human's character), how old memory is summarised to fit context, and how it is shown to the player. The 0034 rules still hold: fiction only, never numbers, never decides an outcome, DM memory never reaches a player. Revisits decision 0034

## Status

Parked by Stas on 2026-12-26; not worked on. Today memory lasts one run (decision 0034).

- **The design so far:** Lev's draft "The Narrator knows the player" with decision 0146, both Proposed and not on main, in table #834, closed unmerged ([the draft at its last commit](https://github.com/StGerman/nat20-table/blob/b88f9d27077d539d7b16071a71bde5cdfa603220/docs/design/narrator-knows-the-player.md), branch `table/narrator-knows-the-player-design`). It covers the human: their own typed lines outlive the adventure on a page they can open and cross out. It drops this task's older plan for the DM's remembered facts; the companions' notes are still open.
- **Asked by Stas and not in the draft (2026-12-19):** one memory, not two. The page and the record of who in the world heard what (`docs/design/witnesses-and-promises.md`) have to be one record. The three changes that needs are proposed in the thread and not answered.
- **Unanswered:** the choices in the draft's §11 (Z2, Z9a, Z9b, N1 to N4), and Copilot's open comments on the PR. Four are high: whose page it is when two games run at once; deletion that leaves the lines in the transcripts; the player's text read by the Narrator as instructions; a remembered line changing which check is asked for.
- **Without it:** the hero's own line in the escort paper lives to the end of the prologue (`docs/design/creation-and-prologue-design.md` §6), and a claim the world heard ends with its adventure (AGT-185).
