---
type: Task
id: ENG-84
title: "The class kit: what the two pilot classes could not say in JSON and Lua"
pri: P1
dest: Fork
size: M
state: done
---

Risk 2 (design §13): how much of a class is registry JSON is not known until the pilots (CHR-20, CHR-21) are built.

Done: each part the Ranger and Sorcerer pilots needed in Rust, one PR per part if it needs Rust; the later classes use them.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-25. Each part the two pilots needed, one core PR each:
1. Expertise at level up: core #232. `LevelUpPrompt::SkillProficiency` gains `expertise: bool`, and the session offers the skills the hero is proficient in. The Ranger's Deft Explorer uses it; the Rogue and the Bard will.
2. A feat's spells cast with a named ability: core #233. A feat may name `spellcasting_ability`. Druidic Warrior (the Ranger, Wisdom) and Blessed Warrior (the Paladin, Charisma) are built with it.
3. Horde Breaker: core #235 (`systems/horde_breaker.rs`). The engine makes the second attack, as with Cleave: the nearest foe within 5 feet of the first target, hit or miss, once on each of her turns.
4. The Hunter's Prey changed at a rest: core #236. `take_colossus_slayer` and `take_horde_breaker`, out of a fight, spend a change that a Short or Long Rest gives back. Lua gains `in_combat`.
5. A spell save DC bonus from an effect: core #231. Effect modifier `spell_save_dc`, used by Innate Sorcery.
6. A created spell slot above the maximum: core #231, in data and Lua. The effect `created_spell_slot_<level>` adds the slot, and a Long Rest ends it.

Two of these make a choice for the player, which Stas can turn into a question later. Horde Breaker's attack is automatic and the engine picks its target. The Hunter's Prey change lasts from the rest until it is used, not only at the rest's end.

Found here and filed as ENG-92: swapping a granted cantrip when a class level is gained.

Things' table #942 pinned core #231 to #233. This task's PR pins #235 and #236 (fork `master` 0f31d9d).

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 10, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: CHR-20, CHR-21.
