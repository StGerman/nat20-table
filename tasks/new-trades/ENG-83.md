---
type: Task
id: ENG-83
title: "A narrated spell carries its own words and leaves a named effect while it lasts"
pri: P1
dest: Fork
size: S
state: done
---

ENG-55's shell records a narrated cast with no words, so the Narrator tells it from the spell's name alone and invents the rest.

Done: rules N1 to N3 (design §5, decision 0153); the narrated spells already in core that last get their effect.

Lowest layer (decision 0080): a test with no model (core); exit row 3.

## Status

done 2026-12-25 by core #220 and core #223 (fork master a49c5cf, pinned by the PR that closes this task).
- **N1 and N2, core #220 (data only).** A narrated spell that lasts gains a phase that lays an effect named for it, with no rule, until its duration or Concentration ends. On the caster: Dancing Lights, Darkness, Detect Magic, Minor Illusion, Pass without Trace, Speak with Animals, Unseen Servant, and Thaumaturgy's altered eyes, fire play and tremors. On a target that fails its save, to the end of its next turn: Command. Tests: `core/tests/spell_narrated.rs`.
- **N3, core #223.** `SpellFlag::Ritual` is set on Detect Magic, Speak with Animals and Unseen Servant, and S1 checks the tag against the seed. A ready Ritual spell is also offered as a spell context with `ritual: true`, at its own level, with no slot or use, only out of a fight. Tests: `core/tests/spell_ritual.rs`.
- **Not done:**
  - Ray of Enfeeblement stays a placeholder cast at the caster; it is modelled with the level 2 spells.
  - The ten extra minutes of a Ritual are not counted.
  - The Wizard's Ritual Adept goes to CHR-23.
- **Done at the table 2026-12-26 (CON-112, contract 1.0.0-dev.101; design §7, PR 29):**
  - the spell's own words on `action` (`narrated`, from the spell's summary);
  - the `dm` paragraph;
  - Dina's rule;
  - showing a Ritual cast as its own option.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 9, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z).
