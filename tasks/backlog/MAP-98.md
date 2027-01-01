---
type: Task
id: MAP-98
title: "A paper read aloud is written in the run's language"
pri: P2
dest: Ours
size: S
state: todo
---

The papers the company reads aloud are English in the packs: the tail paper of *The Lodger's Birthday* in the scene and on the reader's card (prologue party design S8), the company's own paper in the lore, the carters' terms the scribe writes down at the table. At a Russian table the companion who reads one, or the Narrator, puts it into Russian anew each run, so the same paper has other words every time, and the hero marks a text nobody wrote. The Russian of the prologue's papers stands only in nat20-studio's `references/prologue/`, which no table reads.

Found by Zoya on studio #67 (her debt D3) and by Codex's review there; left out of that pack on purpose, since the format has one text for a paper.

To settle when it is taken up:

- where a paper's second language lives: beside the English block in the scene and on the card, or in one file of the pack that both name;
- what `pack load` checks then (today: a quoted block on a card is word for word a block of some scene);
- whether the table picks the block by the run's language before the prompt is built, so no model translates a paper.

Done when a Russian run of the prologue's gate scene reads the tail paper in the pack's own Russian words, the same on two runs.

Lowest layer (decision 0080): `pack load` for the two texts being one paper; a test with no model for the block the prompt gets in each language; Vera for the Russian paper.

## Status

todo. Filed 2026-12-30 with the lock bump that brings *The Lodger's Birthday* in, as promised on studio #67's review.
