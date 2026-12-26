---
type: Task
id: DAT-14
title: "The coverage check: `nat20-dev coverage`, the tier 1 list and the hold list"
pri: P1
dest: Ours
size: M
state: done
---

Nothing says which tier 1 entries a party can meet in Wend.

Done: design §4.1, §4.2, rules K1 to K3. `crates/nat20-devkit/data/tier-one.csv` (437 rows: 217 monsters, 141 spells, 79 magic items; `kind,id,name,needs_caster,waits_on`), `docs/scope/tier-one-hold-list.csv` with its two rows (Merfolk Skirmisher, Merrow), one function in the server's adapter that lists the registered ids of a kind and a class's spells, the command, `--exit`, and the CI step on `content.lock`. No contract change.

Lowest layer (decision 0080): a test with no model (a fixture tree, in CI); exit rows 1 and 1a.

## Status

done 2026-12-26 (table #983). `cargo run -p nat20-devkit -- coverage`, in CI's `rust-test` on core's pin and `content.lock`. Core at d8a6ee9 and nat20-studio at 2493242: 9 monsters, 77 spells and no item placed, 351 rows waiting, 2 held. How it reads what the design left open:

- An SRD entry that is many core items lists every id, with a space between ("Weapon +1", "Weapon of Warning", Adamantine and Mithral Armor, Ammunition +1, Potion of Resistance): registered when core has them all, placed when the world has one.
- `needs_caster` marks 42 spells: the 18 of Wave 0 and 24 that shape a scene. The thread that owns the content checked the list and every `waits_on`; Sleep, Silent Image, Invisibility and the Tiger have a provisional home its content PRs may change.
- `waits_on` holds the task that will place the row, not a wave's name. A core pin that registers spells of an offered class, and a lock bump that places anything, clears the cell in the same PR: K2 fails until it does.
- A held row core does not have yet waits as well: K1 wants a row that waits on nothing to be registered. For the Merfolk Skirmisher and the Merrow the wait means "until Water puts them in core" and nothing else: nobody writes them a scene.
- A scene with variants (API-98) places the creatures of every variant, as design §4.4 says.
- Placed also counts what the design's table does not name: a scene file written by hand, a card's fight, a person a card or the company brings, and a wagon's team. An entry of `stat_blocks` no scene names does not count.
- A caster is a character at the world's table until a stat block can cast (ENG-64). A stock is a record's `carries.items`; a find has no data form yet (`milestone.md`).
