---
type: Task
id: CHR-20
title: "Ranger, levels 1 to 4, with the Hunter (pilot)"
pri: P1
dest: Fork
size: M
state: done
---

Core has no Ranger. It is the first of two pilot classes: what needed Rust goes into the PR body and into ENG-84.

Done: the Ranger and the Hunter by SRD 5.2.1, every feature carried, told or dropped with its taker (K1 to K3); Hunter's Lore on the knower's own sheet (decision 0153, 4A); its account file and PROGRESS.md rows.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-25 by core #228 (fork master 57cba5d; the next table pin brings it).
- **Carried:**
  - Spellcasting: Wisdom, half caster, prepared from the whole list.
  - Favored Enemy: Hunter's Mark always prepared, and cast without a slot by `resource.ranger.favored_enemy`.
  - Weapon Mastery: two kinds.
  - Deft Explorer: an effect with no rule.
  - The Fighting Style: Archery, Defense, Great Weapon Fighting, Two-Weapon Fighting.
  - The Ability Score Improvement.
  - Hunter's Lore: an effect with no rule.
  - Hunter's Prey: Colossus Slayer.
  - New spells: Hunter's Mark and its move, Alarm, and Detect Poison and Disease (both narrated rituals).
  - Tests: `core/tests/class_ranger.rs`; K1 and K2 build the Ranger to level 4.
- **Told:** Deft Explorer's two languages, since core has no languages.
- **Dropped to ENG-84:** Deft Explorer's Expertise, Druidic Warrior, Horde Breaker, and changing the Hunter's Prey at a rest.
- **Hunter's Lore on the sheet:** CON-113. Core records the effect `effect.ranger.hunter.hunters_lore` on the hunter, and `effect.spell.hunters_mark` on the quarry with the hunter as its applier. The table reads the quarry's immunities, resistances and vulnerabilities from those.
- **Rust it needed:** two level-up fixes.
  - A class's always-prepared spells at its first level were lost.
  - A subclass's prompts at the level it is chosen were dropped. That one is an upstream bug.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 12, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: DAT-6, ENG-78.
