---
type: Task
id: DAT-5
title: "SRD bestiary seed, its self-check, the accounting test and the brief (core)"
pri: P1
dest: Fork
size: M
state: done
area: "10. Data pipeline"
---

Core has no SRD-side record to check a stat block against: the numbers test holds 11 rows in Rust, and no test says that every SRD entry of a block is carried or dropped.

Done (design §6, §12 PR 1): `core/tests/data/srd-5.2.1-monsters.json`, numbers and entry names only, taken by a script from the SRD 5.2.1 export for the box's 120 monsters and the 11 already tested, with `ATTRIBUTION.md` beside it; compared once with 5e-bits SRD 5.2, each disagreement listed in the PR and that row `held` (design §15 question 7); the Basilisk's row `held` with Stas's reason (held with Petrified until a box brings a way back from stone, 2026-12-12); the seed's self-check (HP from hit dice, modifiers, PB-based bonuses, XP by CR with CR 0 at 0 or 10); the numbers test reads the seed (the 11 Rust rows and Goblin Minion move to it); the accounting test (B2 to B4, B7) with an account file for each fork SRD block and the fork-side map for upstream's; the CR 0 XP override on a block; the brief "Adding an SRD stat block" in the fork's `CONTRIBUTING.md`. In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); carries exit rows 2 and 3's tests.

## Status

done 2026-12-13: core #112 merged (2026-12-13 19:32Z). The seed `core/tests/data/srd-5.2.1-monsters.json`, 131 rows, with its attribution; an account file `core/tests/data/monsters/<id>.test.json` per block; the CR 0 XP override; the stat-block test now compares Initiative (Guard Captain got Initiative proficiency). Held in the seed: Basilisk (Stas, Petrified), Mule (5e-bits lacks Hooves), Giant Frog (Stealth +4 fails the self-check). On the table when API-70 pins it.

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 1, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: nothing open; scope and design are merged. Size: Yan's, from the design's list; the design gives none.
