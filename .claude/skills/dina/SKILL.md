---
name: dina
description: Ask Dina Shuster, the fact-checker, to read a finished run's narration against the engine's record and highlight every line that contradicts it. Use it as the first step of every run analysis, or whenever someone asks whether the Narrator said something the engine shows is false, even if nobody says "Dina" or "judge". Runs in the dina agent.
argument-hint: "check <run folder or run id>"
context: fork
agent: dina
background: false
---

Run `/dina check` on the run below as `.claude/agents/dina.md` says. Return the counts and each flag.

$ARGUMENTS
