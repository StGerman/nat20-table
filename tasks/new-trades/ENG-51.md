---
type: Task
id: ENG-51
title: "The cleric pregen cannot level up to 4: core refuses the answer"
pri: P1
dest: Fork
size: S
state: done
---

Found by AGT-146's walk of every level-up choice. After the cleric pregen's level 3 spell pick (any of the three), `level_up` toward level 4 at 2,700 XP answers `internal`, "Core refused an answer in maren's level-up." A saved Maren with that XP can never level again.

No shipped run reaches 2,700 XP yet: saved parties stand at level 3.

Check: the cleric pregen at 2,700 XP levels to 4 on the recommended picks: test, no model.

## Status

done. No longer reproduces after the upstream sync (core #180): driven through the table at d91978b, Maren reaches level 4 with any level 3 spell. `level_four::a_cleric_who_prepared_a_domain_spell_at_level_3_reaches_level_4` pins it (core #181, 2026-12-24).

Earlier note:

todo. Moved from the backlog to New trades on 2026-12-24 (table #905, design §12 PR 2, with ENG-50's core half). Priority P1 since then. Diagnose on the synced `master` (core #180), where `level_up` says why it refuses. Waits on: nothing.

Earlier note:

todo.
