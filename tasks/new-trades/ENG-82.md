---
type: Task
id: ENG-82
title: "Wild Shape: a form laid over a creature"
pri: P1
dest: Fork
size: L
state: done
---

The Druid's Wild Shape needs a creature to take a beast's statistics while keeping its own Hit Points and mind. Core cannot lay one block over another today (design §13 risk 1).

Done: rules W1 to W8 (design §5) as a kit, tested on a bare creature given a form; the first commit is one test, a level 2 druid as a Wolf (the cheapest check of risk 1).

Lowest layer (decision 0080): a test with no model (core); exit row 3.

## Status

done 2026-12-25 by core #219 (merge 64924ac on fork master): an effect with `form: <monster>` lays a Beast's block over its creature (`components/effects/form.rs`), and Wild Shape is built on it, tested on a level 2 Fighter given the feature (`core/tests/wild_shape.rs`, 9 tests).
- W1: a Bonus Action and a use of `resource.druid.wild_shape` (two, one back on a Short Rest, all on a Long Rest).
- W3: Temporary Hit Points of `class.druid.level`. Every SRD class now has its `class.<name>.level` variable, 0 until its class lands, so this reads 0 until the Druid class.
- W4: Armor Class, speed, size, senses, Strength, Dexterity, Constitution, natural weapons and traits are the block's. Hit Points, Hit Point Dice and mental scores stay hers. The block's skill and saving throw proficiencies are added to hers.
- W5: no spell is offered in a form. Concentration on a spell already cast holds.
- W6: what she wore and carried merges into the form and comes back as it was.
- W7: the form ends on her Bonus Action, on another form, on Incapacitated (0 Hit Points included) and on death.
- W8: the block's Hit Points are never read.

Left for the Druid class PR (CHR rows):
- W2: known forms and their choice at level-up. All four recommended forms are offered as variants for now: Rat, Riding Horse, Spider and Wolf.
- W7's hours equal to half the Druid level: a lifetime can't read a variable, so the form lasts one hour. At level 4 it should last two.
- W4's "higher of the two bonuses": a proficiency the block has only through a mental score is not counted.
- A creature in a form is not saved or replicated.

Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 8, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z).
