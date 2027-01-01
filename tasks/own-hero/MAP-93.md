---
type: Task
id: MAP-93
title: "The Mill reads the hour: Edna at the well, the unsigned hero, the lost yard (own hero, prologue party PR 7)"
pri: P1
dest: Ours
size: M
state: partial
area: "7. Maps and scenario (E7)"
---

`docs/design/prologue-party-and-handoff-design.md` H7, §4 and §10 Decisions 4, 5 and 7, in nat20-studio, then the `content.lock` move here:
- Edna's lines in the Mill's Scene 1, one for each deed the prologue's endings write for the Mill, from her page in `references/prologue/npcs/edna.md`, and what she `remembers` in the world's people. She reads deeds, never a balance.
- The hero who did not sign, written beside the company's paper: same pay, never asked again.
- One clause on the green for a hero whose yard was lost.
- The last scene's three endings, `promised_edna_home`, `settled_ednas_rye` and `reached_the_green`, and its last bullet, which still says to hand over at once with no heading.

The table's half also turns on the check CON-153 leaves out: every prologue deed meant for the Mill has a line there.

The line to MAP-60: this row is what the prologue's hour did, read by deed or by who signed. MAP-60 is what the arrivals book says of the hero, their marks and origin. Both edit the Mill's Scene 1, so this one goes first.

Done: every deed has its line, and `pack load` fails without one. Lowest layer: a test with no model (`pack load`); then the Mill's half of design exit row g, a live run smaller than the exit run (the Mill's Scene 1 from a saved party, `nat20-dev play --roster`: Edna says the line for the yard's deed). Zoya's board check and Vera's read quoted in the PR.

## Status

partial. 2027-01-01: the Mill's lines are in the game (studio #77, reviewed as studio #69; `content.lock` names it), with the rule for a death among the prologue's people that Zoya worded, and the table's check is on main (table #1184). Left: one sentence on that check in the studio's `scenarios/README.md`; the Mill's half of design exit row g, the live run of Scene 1 from a saved party. Still for Stas, unbuilt: Zoya's line for the scribe's card about the name beside the marks, and Vera's read that a name written without asking made her a passenger.

Before that: partial. 2026-12-30: the lines are written and wait in nat20-studio (studio #69, on top of the pack's studio #67; Zoya's read and Vera's two reads are quoted there): the last scene's three endings, Edna at the well by deed and where she said she would wait, the sentence after a lost yard, the hero who did not mark, what Edna `remembers`, and the eldest carter as a person of the world. `pack load` has the check with no model (`pack/company/reads.rs`): where the pack that follows names a person of the world, it has a line that names each deed of this pack that person remembers. "For the Mill" is told that way, since a pack marks no deed: Hannah, whom the Mill never names, is *The Way Back*'s to read. `walked_with_the_tail` is read only by the Mill's prose (Edna was not at the quay gate), so no check holds its line and the generated index still lists it as owed. Left: the `content.lock` move once studio #69 is merged; one sentence on the check in the studio's `scenarios/README.md`, after studio #66; the Mill's half of design exit row g, the live run of Scene 1 from a saved party. Not built, for Stas: Zoya's line for the scribe's card about the name beside the marks, and Vera's read that a name written without asking made her a passenger.

Was: todo. Lane D, after API-121 and MAP-58: a `remembers` line for a deed no pack writes fails the deed check. Edna's own entry in the world's people, with name forms, look and notes, is in studio #58, open since 2026-12-27. Written 2026-12-30 (Yan) from the accepted design, PR 7 of its §8 (decision 0169; Stas's cards of 2026-12-28, recorded in table #1117).
