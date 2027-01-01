---
type: Task
id: CON-74
title: "The idle limit"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: Spec R6 and `docs/design/cloud-host-fly-design.md` §3: `--idle-limit 30m`; a table with no phone connected (neither seat nor agent wire, CON-96) for 30 continuous minutes ends as an operator stop, whatever wake is open (0140 §3); any reconnect resets the clock; the game Machine then writes its closing marker, hands over unsent chunks (CON-76) and exits. Home `nat20 serve` keeps no limit.

## Status

done, 2027-01-01, with CON-77: `nat20 game --idle 30` (`crates/nat20-lobby/src/machine.rs`). The seat is what counts: the phone's agents come and go with it. The table is put away as an operator stop does, and the lobby is told where the story stopped. Handing over unsent chunks is CON-76's.

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-b) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`); updated 2026-12-15 for decisions 0140 and 0141. Exit row 3 (the idle half). Builds on the Rust table after the cutover (CON-55, CON-56).
