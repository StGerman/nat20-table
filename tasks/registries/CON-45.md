---
type: Task
id: CON-45
title: "Developer mode, its screen, and the recorder that turns a moment into a tape"
pri: P2
dest: Ours
size: S
state: wont-do
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §7.6, #14 §5.5, #15 §10 (PR 9). In StGerman/nat20-app. Needs CON-44 and nothing else.

Done means:
- Developer mode: on in a debug build, on in any build after seven taps on Version, off by its own switch; a "Developer" row in Settings and a "Dev" capsule at the table, neither while it is off.
- The screen, English only: the table (host, port, socket, wire, hash match, run, "Paste a link" with "Sit at the table"), the seat (last `seq`, held lines, open ask, faults and their log), the relay (calls carried, last call's time, when the sign-in refreshes; never a token), the reduce and rebuild times.
- "Record this table" writes the seat's messages and the app's own actions as a tape in the golden script's format; "Share the recording".

Check: the mode on and off, the capsule, a pasted link sits: test, no model (UI test on the simulator). A recorded tape replays to the same screen: test, no model (SwiftPM).

## Status

todo. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design).

2026-12-05, Won't Do after Lev's triage of the open phone UI items (Stas: «Won't Do - отменяем»): wont-do. Developer mode, its switch and "Paste a link" are built (nat20-app #20, #30). The recorder would copy what every run folder already holds in `seat-wire.jsonl`, the format the goldens replay. Lost: seat and relay numbers on the phone, the app-only "roll shown" action in a tape.
