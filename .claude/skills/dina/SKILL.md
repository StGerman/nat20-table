---
name: dina
description: Ask Dina Shuster, the fact-checker, to read a finished run's narration against the engine's record and highlight every line that contradicts it. Also asks her to check the suggester, the three moves offered to the human, scene by scene (`moves`). Use it as the first step of every run analysis, after a finished scene of a game with a human when the suggestions are on, or whenever someone asks whether the Narrator said something the engine shows is false, even if nobody says "Dina" or "judge". Runs in the dina agent.
argument-hint: "check <run folder or run id> | moves <run folder or run id>"
context: fork
agent: dina
background: false
---

Run `/dina check` or `/dina moves` on the run below, as asked, the way `.claude/agents/dina.md` says; `check` when neither is named. Return the counts and each flag, and for `moves` each scene's note.

$ARGUMENTS
