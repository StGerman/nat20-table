---
type: Task
id: CON-41
title: "The game on the Mac shows the table's link as a QR code"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #13 §7.6 and §14, #14 §5.3 L8; Stas, 2026-12-04: «игра на Mac показывает QR-код. Да!».

Done means:
- Where a `--seat-lan` run starts, it prints the `fineprint://table?…` link as a QR code in the terminal, beside copying the link as today. The code carries the same link, tokens included, and lasts as long as the run.
- The QR library is under a permissive licence (Rule 7).

Check: the printed code decodes to the printed link: test, no model. Stas scans it with his iPhone and sits: a person (inside CON-28's check).

## Status

done. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design). Landed 2026-12-04: a `--seat-lan` run prints the first link as a QR code (`game/src/play/qr.ts`, half blocks with explicit dark-on-light colours and a 4-module quiet zone) above the links it prints and copies today. Library `qrcode-generator` 2.0.4 (MIT, no dependencies); the test decodes the printed lines with `jsqr` 1.4.0 (Apache-2.0, dev only) back to the link (`game/test/qr.test.ts`). Today's app opens from the iPhone camera through its `fineprint://` scheme; the in-app scanner is CON-28's. Stas's scan stays inside CON-28's check.
