---
type: Task
id: CHR-19
title: "Kit sits in Maren's seat: his folder, his face and the Mill's lines"
pri: P2
dest: Ours
size: M
state: partial
---

Stas put Kit in the party in place of Maren, playable by the human and by an AI (2026-12-23; design `docs/design/trickster-paladin-design.md` §2 and §5). The work is in nat20-studio, then the `content.lock` move here:

- `characters/kit/`: `character.md`, `build.json` and his face; the card says he signed the lord's sheet before Ulf read it aloud, and that his goddess is Embra;
- Kit where `maren` stands in the Mill's Scenes 1, 3 and 5, in its `adventure.json` and in `worlds/wend/world.json`;
- the cards of Bren, Ilsa and Torva, which name her;
- the lore's page on the seven, his cell on the bible's compass and his column in its company table;
- a new name for the missing boy in the Godmother prototype, who is also called Kit.

Maren's folder stays whole, in reserve. Zoya and Vera read the lines before they go to Stas.

Check: the Mill loads with Kit as the human's character, and with Bren as the human's and Kit as an AI (table test, no model); Scenes 3 to 5 with an AI Kit and a human Bren leave the human the say in the talks (live run, `play:scene`).

## Status

partial. Kit sits in the party: his folder and his seat in the Mill, *Fair in Wend* and *The Way Back* (nat20-studio #12), and the table reads that content. A made Cleric takes his seat, where Maren's used to be; `live.rs` seats him as the human's character and beside a human Bren. The Godmother prototype's boy is Joss in the studio. Left: his face (three variants, Stas picks), Joss in this repository's two Godmother designs, and the live run of Scenes 3 to 5. API-82 lets him cast healing on himself.
