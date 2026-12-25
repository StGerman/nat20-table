---
type: Task
id: ENG-85
title: "Metamagic for the Sorcerer"
pri: P1
dest: Fork
size: M
state: done
---

Without Metamagic a Sorcerer's level 2 is Font of Magic alone. Stas took it into this box (scope §9 question 3, 2026-12-24).

Done: the SRD's Metamagic options that need no rule outside this box, the rest dropped with a note naming its box.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-25. core #237 and core #238 build all ten SRD options; this task's table PR pins them (fork `master` 9749c80).
- At level 2 the Sorcerer chooses two options (`choice.sorcerer.metamagic`).
- An option is chosen before the cast by its own action (`action.sorcerer.metamagic.<option>`), which costs nothing, and lasts until the end of the turn. The next spell it can change costs its Sorcery Points more and takes that option. A spell it can't change costs nothing more (`systems/metamagic.rs`).
- Careful and Heightened Spell name their creatures when they are chosen: their actions target those creatures.
- Heightened Spell keeps its Disadvantage on the repeat saves against what the spell laid.
- Seeking Spell is paid only on a miss, once in a casting.
- Distant Spell makes a touch spell's range 30 feet; core writes touch as 5 feet.
- Twinned Spell raises the spell's level for its targets only, and not for darts or rays that may strike one creature twice.
- Subtle Spell has no rule in core, which casts no component: the Narrator tells it.

Choices made for the player, which Stas can turn into a question later:
- The option is a step of its own before the spell, not a form of the spell's option.
- Careful and Heightened Spell name their creatures in that step.
- Empowered Spell's engine picks which dice it rolls again: the lowest under their average.

Not in this task: the two more options at levels 10 and 17, which are past level 4. Until API-83's labels, the table names an option from its id, for example "Sorcerer Metamagic Quickened Spell".

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 11, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CHR-21.
