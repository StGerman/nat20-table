---
type: Task
id: CHR-33
title: "Every hero's sheet says what each spell and feature does"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

Stas, 2026-12-26: AI players and the human read what each of the hero's spells and features does from the start of each scene. Until now the sheet had only names; the texts came with a fight's options. In eight long Mill runs of 12-13 to 12-25 an AI player was given one action outside a fight, and Kit cast nothing there.

## Status

done (2026-12-26). Done here: `summary` on the sheet's spells and features and `mastery` on its weapons (contract `1.0.0-dev.108`), the seat's words for them in both languages (`told`, `things/lines.json`), the players' prompt on using a power outside a fight, and an "Outside a fight" line for the five trades that had none. A table test holds that every feature up to level 4 has a line. Core has a summary for every spell since core #271, which the next pin brings.

The app draws both since app #133. Read live in two all-AI games of The Yellow Flag that evening: in English Kit cast Unseen Servant and Guidance outside a fight; in Russian his Lay on Hands on a sick man reached nobody, which is AGT-204. Kit's javelins: AGT-203.
