---
type: Task
id: DAT-14
title: "The coverage check: `nat20-dev coverage`, the tier 1 list and the hold list"
pri: P1
dest: Ours
size: M
state: todo
---

Nothing says which tier 1 entries a party can meet in Wend.

Done: design §4.1, §4.2, rules K1 to K3. `crates/nat20-devkit/data/tier-one.csv` (437 rows: 217 monsters, 141 spells, 79 magic items; `kind,id,name,needs_caster,waits_on`), `docs/scope/tier-one-hold-list.csv` with its two rows (Merfolk Skirmisher, Merrow), one function in the server's adapter that lists the registered ids of a kind and a class's spells, the command, `--exit`, and the CI step on `content.lock`. No contract change.

Lowest layer (decision 0080): a test with no model (a fixture tree, in CI); exit rows 1 and 1a.

## Status

todo. Filed 2026-12-25 from `docs/design/tier-one-in-the-world-design.md` §13 PR 2 (table #906). Waits on: nothing open. The hold list lies under `docs/scope/`, so this PR needs Stas's `/lgtm`. `waits_on` is filled from the registries at the pin on the day, not from the recount of 2026-12-24: at pin 70731ca core holds 131 monsters, 52 spells and 51 magic items of the list (fork `master` 557247f: 131, 78, 51). One SRD entry can be many core ids ("Weapon, +1" is a file per weapon, Potion of Resistance a file per damage type), and the list has one `id` column: the PR says how such a row counts. A find at a place has no data form today (`milestone.md`, Status).
