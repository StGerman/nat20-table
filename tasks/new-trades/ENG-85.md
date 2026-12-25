---
type: Task
id: ENG-85
title: "Metamagic for the Sorcerer"
pri: P1
dest: Fork
size: M
state: partial
---

Without Metamagic a Sorcerer's level 2 is Font of Magic alone. Stas took it into this box (scope §9 question 3, 2026-12-24).

Done: the SRD's Metamagic options that need no rule outside this box, the rest dropped with a note naming its box.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

partial 2026-12-25. Part 1 is core #237, pinned by this task's table PR (fork `master` 5f9247a):
- The Sorcerer chooses two options at level 2 (`choice.sorcerer.metamagic`), of the five built: Empowered, Extended, Quickened, Subtle and Transmuted Spell.
- An option is chosen before the cast, by its own action (`action.sorcerer.metamagic.<option>`, no cost), and lasts until the end of the turn. The next spell it can change costs its Sorcery Points more and takes it; a spell it can't change costs nothing more (`systems/metamagic.rs`).
- Subtle Spell has no rule in core, which casts no component: the Narrator tells it.

Two choices made for the player, which Stas can turn into a question later: the option is a step of its own before the spell, not a form of the spell's option; and Empowered Spell's engine picks the dice it rolls again (the lowest under their average).

Left, part 2: Careful, Distant, Heightened, Seeking and Twinned Spell (the targets' saves, the attack roll after a miss, the spell's range and targets). They stay dropped in the Sorcerer's account as `Metamagic / Careful, Distant, Heightened, Seeking and Twinned Spell`. The table names an option "Sorcerer Metamagic Quickened Spell" from its id until API-83's labels.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 11, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CHR-21.
