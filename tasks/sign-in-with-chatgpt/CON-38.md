---
type: Task
id: CON-38
title: "Remove the old shell and server-side sign-in"
pri: P2
dest: Ours
size: S
state: done
---

Decision 0105 and the 4a brief §5 (step 8). Stas, 2026-11-28: new code kept apart from old, with the legacy cleaned up. One PR removes:

- `shell/` and `.github/workflows/shell.yml`, the old SwiftUI shell;
- server-side sign-in from the shipped table, kept only as `DirectTransport`.

Marked `DEPRECATED(CON-38)` until then (`git grep "DEPRECATED(CON-38)"`):

- `shell/README.md` and `.github/workflows/shell.yml`;
- the page's `shell=native` mode: its branch in `game/src/page/main.ts`, `Shell` in `app.ts`, the `.native` rules in `page.css`, and `game/e2e/shell.spec.ts`. `chromeOf` and `game/test/page-chrome.test.ts` stay: the golden script reads them (CON-42 takes their mark off);
- the page's `app=fineprint` mode (`main.ts`, its CSS), which only the app's WebView used (it leaves the app in CON-28); marked by CON-42;
- a table started for the phone (`--seat-lan`) serving the page's files: until then they hand out every portrait with no token, so the art gate covers `/art` only (nat20-app #13 §5). The browser seat on 127.0.0.1 keeps them;
- `WebSeat.listen()` with its `host` and `port` options: the seat-wire tests move to `listenTable`;
- the "old app" line `--seat-lan` prints in `game/src/play/driver.ts`.

Server-side sign-in is already `DirectTransport` alone (table #538): nothing else to remove there.

It lands after CON-37 passes and CON-28 ships the native frame that takes the WebView out of the app, so the phone is never without a client. Decision 0113 replaces 0093's shell over the page with the native app; CLAUDE.md already points at nat20-app.

Depends on: CON-37, CON-28.

Check: CI green without them, and nothing left that imports or builds them.

## Status

todo. Written 2026-11-28 from decision 0105. 2026-12-04: gains `app=fineprint` and the page's files on `--seat-lan`, keeps `chromeOf` (nat20-app #13, #15 §9; decision 0113).

done 2026-12-12, in CON-56's second PR: `shell/` and `.github/workflows/shell.yml` removed, and with `game/` the page's `shell=native` and `app=fineprint` modes, the page's files on `--seat-lan`, `WebSeat.listen()` and the "old app" line. CON-37 and CON-28 were done, so no client depended on them.
