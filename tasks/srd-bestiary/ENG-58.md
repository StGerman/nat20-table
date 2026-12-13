---
type: Task
id: ENG-58
title: "Grappled and the Escape action in core, with Giant Crab and Constrictor Snake"
pri: P1
dest: Fork
size: L
state: done
area: "2. Engine correctness (core)"
---

Core has no Grappled condition and no way to break free.

Done (design §5 G1, G2, G4 to G8, G10): Speed 0 that Dash does not raise; Disadvantage against any target but the holder; the Escape action, Strength (Athletics) or Dexterity (Acrobatics) at the holder's choice against that grapple's escape DC, offered as an option with two variants; the grapple ends when the holder is Incapacitated, at 0 HP, dead or gone, or out of the grapple's range; a source holds as many as its block says; a rider grapples only up to the stated size; what a block ties to its grapple (the Crocodile's Restrained) starts and ends with it. Proved by Giant Crab (a rider on a hit) and Constrictor Snake (a save). Left out with PROGRESS.md notes: G3 dragging, G9 release at will. First commit is G4's test alone (design §13 risk 2). In core's own registry tree on `master` (Rule 6): registry JSON over code, a test in `core/tests/` per clause, regenerated `assets/registries/.schemas`, its rows in `docs/PROGRESS.md`, `cargo test --locked` green; the core PR merges with a merge commit.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-13: core #121 merged (Grappled, the Escape action, Giant Crab, Constrictor Snake); G3 dragging and G9 release at will stay out with PROGRESS.md notes.

todo. Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 5, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: ENG-57; ENG-53 for G10's test (done, core #103, pinned in table #723). Size: Yan's, from the design's list; the design gives none. L because an effect instance may need engine code for holder, DC, range and count (design §13 risk 2).

2026-12-13: open as core #121 (`core/srd-bestiary-eng-58-grappled`), auto-merge on (merge commit); goods in transit, not done.
