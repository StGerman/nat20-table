---
type: Task
id: CON-40
title: "The pause leaves the table"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §14 and #14 §5.8 R5; Stas, 2026-12-04: «Убираем паузу совсем она не нужна, делаем потом менеджмент сессий если понадобится отдельной задачей». Lands before CON-42, so no golden holds a pause.

Done means:
- The seat wire has no `pause`: not in `command`'s names, not in `PageMessage`'s `command`; `WIRE_HASH` changes with it.
- No `paused` prompt in `HumanPrompt`, no paused dock in `page/chrome.ts`, no paused state in the loop (`table/loop.ts`, `Seat.takeCommands`).
- The words that ask for `/pause` are gone in both languages (`paused`, `pausedStatus`, `pausedOnly`, `pausedWait` in `table/words.ts`).
- The relay's wait for a locked or signed-out phone (CON-36) is untouched: it is not a pause and shows nothing new.

Check: `git grep -i pause` in `game/src` finds only the relay's wait; a seat-wire recording with a locked phone still resumes the same turn: test, no model.

## Status

done. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design). Landed 2026-12-04: `pause` is gone from the seat wire (`command` takes `quit` only), `HumanPrompt`, the loop, the page's dock and both languages' words; `WIRE_HASH` changes with it. The relay's wait for a locked phone is the CON-36 test in `game/test/relay-wire.test.ts`, untouched. The old Mac shell's pause menu (`shell/`, DEPRECATED(CON-38)) is left as it is: it now sends a command the table refuses, and goes with `shell/` in CON-38.
