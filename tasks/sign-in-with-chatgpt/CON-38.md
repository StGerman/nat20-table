---
type: Task
id: CON-38
title: "Remove the old shell and server-side sign-in"
pri: P2
dest: Ours
size: S
state: todo
---

Decision 0105 and the 4a brief §5 (step 8). Stas, 2026-11-28: new code kept apart from old, with the legacy cleaned up. One PR removes:

- `shell/` and `.github/workflows/shell.yml`, the old SwiftUI shell;
- server-side sign-in from the shipped table, kept only as `DirectTransport`.

Marked `DEPRECATED(CON-38)` until then (`git grep "DEPRECATED(CON-38)"`):

- `shell/README.md` and `.github/workflows/shell.yml`;
- the page's `shell=native` mode: its branch in `game/src/page/main.ts`, `Shell` in `app.ts`, `chromeOf` in `chrome.ts` (and `game/test/page-chrome.test.ts`), the `.native` rules in `page.css`, and `game/e2e/shell.spec.ts`;
- `WebSeat.listen()` with its `host` and `port` options: the seat-wire tests move to `listenTable`;
- the "old app" line `--seat-lan` prints in `game/src/play/driver.ts`.

Server-side sign-in is already `DirectTransport` alone (table #538): nothing else to remove there.

It lands after CON-37 passes, so the phone is never without a client. Decision 0093's "one SwiftUI shell over the page" then holds for the nat20-app client, and the CLAUDE.md lines about the shell are shortened to point at nat20-app.

Depends on: CON-37.

Check: CI green without them, and nothing left that imports or builds them.

## Status

todo. Written 2026-11-28 from decision 0105.
