---
type: Task
id: CHR-17
title: "The goblin as a species from SRD pieces, in our overlay (own hero, design §7 E6)"
pri: P1
dest: Ours
size: M
state: todo
area: "4. Characters (E4, E5, E9)"
---

Design §4.7 and §7 E6: `nat20_demo::species.goblin`: Small, Darkvision, Nimble Escape as the Goblin Warrior has it (the Hide half written on the sheet in words and inert, Hide being out). Our own words; Rule 6 puts adventure-only content in this repo's overlay.

Done: the goblin joins exit row 1's test and exit row 10's generated builds. Lowest layer: a test with no model (engine).

## Status

todo. Lane B, beside CHR-16. Size: the design says S; M here because main has no species overlay to load (`content/registries/` is not in the tree, and the adapter passes `nat20_demo::` through for monster ids only), so the PR may have to make the overlay load first; if core loads it as it stands, it is S. MAP-61 and CHR-18 wait on it. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.
