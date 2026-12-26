---
name: dina
description: Ask Dina Shuster, the fact-checker, to read a finished run's narration against the engine's record and highlight every line that contradicts it. Use it as the first step of every run analysis, or whenever someone asks whether the Narrator said something the engine shows is false, even if nobody says "Dina" or "judge". `moves` reads the suggester instead, the three moves offered to the human. Runs in the dina agent.
argument-hint: "check | moves <run folder or run id>"
context: fork
agent: dina
background: false
---

The first word below is the procedure and the rest is the run. Follow that procedure as `.claude/agents/dina.md` says, and only that one: `check` (also when no procedure is named) or `moves`. Return the counts and each flag; for `moves`, the note of each scene too, and one line saying that this reading was made on Haiku, which misses about half of what Sonnet flags.

$ARGUMENTS
