---
type: Task
id: CON-33
title: "The phone finds the table"
pri: P1
dest: Ours
size: S
state: wont-do
---

`docs/design/sign-in-with-chatgpt-system-design.md` §5.2; scope In 8; Stas's pick, 2026-11-28 (card «Где живёт сервер стола в этом milestone?»: «Mac + Bonjour, заявка в OpenAI»). «Play on a phone» in the Mac menu turns on a home-network listener and announces it over Bonjour (`_fineprint._tcp`); the phone lists the table by the Mac's name, with no address or link typed. The first time, the phone and the Mac show the same four-digit code and the player confirms it on the Mac; the phone then keeps its token. Token and port kept in the data folder, so a known phone reconnects after an app restart; turning the toggle off makes a new token and forgets the phones. The link screen stays for a browser in a checkout. The phone's connect screen changes, so its lines go to Vera.

Depends on: CON-32.

Check: scope §4 row 12: token and port across a restart, Bonjour only while the toggle is on, no seat without a confirmed code (test, no model); the iPhone finds Stas's Mac at home (a person).

## Status

todo. Written 2026-11-28. Beside it, outside the repo: Stas sends OpenAI's interest form for hosted SIWC; a hosted server is its own milestone after the answer (decision 0100).

2026-11-28, decision 0105: still wanted, after CON-37. The phone's half lands in the nat20-app client; until then, the phone takes the `--seat-lan` link.

2026-12-05, UI sweep (Stas: «Зачистим сразу все что устарело»): wont-do. Bonjour and the Mac's list were replaced by a QR code on the Mac and a scanner in the app (Stas, 2026-12-04, nat20-app #14 §9 row 4), built by CON-41 (table #576) and nat20-app #20. A list of tables to sit at waits for a deployed table server (nat20-app #14 §3).
