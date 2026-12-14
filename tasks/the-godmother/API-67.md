---
type: Task
id: API-67
title: "A fight the party loses writes a loss deed and closes the pack"
pri: P1
dest: Ours
size: S
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

The bible's Consequence 4: a total party loss ends the quest, never the world (Stas, 2026-12-06). Shape: decision 0135 (accepted with table #721); design §13 T2, §6 rule 15, §10; exit rows 13, 21, 28 and 36.

Done means, contract first (Rule 1): a fight's header takes `on_loss` beside `on_end`, not inside it; a fight with no party participant standing writes the `on_loss` deed and no sleeper outcome, and a won fight writes what main writes; a pack declares `closed_by`, and a new session of that pack on a world holding the deed is refused with `pack_closed`; fixtures and a CHANGELOG line. First users: the Godmother's two fights. The Mill's `mill_lost` and its readers are Zoya's board, not this row.

## Status

todo. Moved from the backlog to the Godmother on 2026-12-13 (Yan) and raised to P1: the pack's exit rows 13 and 21 need it. The old "Done means" (`on_end` with `when: lost`) is replaced by decision 0135's shape. Waits on API-73 (the header's wire). The saved world's half is AGT-173.
