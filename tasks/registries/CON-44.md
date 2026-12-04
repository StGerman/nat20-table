---
type: Task
id: CON-44
title: "The app builds its own screen: the Screen module, green against the goldens"
pri: P1
dest: Ours
size: L
state: done
area: "8. Agents, game loop, interface (all new)"
---

nat20-app #15 §3, §4, §6.2, §8 (PR 3); decision 0113. In StGerman/nat20-app. After CON-43.

Done means:
- `Packages/TableKit/Sources/Screen/`: `Screen`, `Action`, `reduce` and the ported rules of `page/reduce.ts`, `chrome.ts`, `labels.ts`, the parts of `ui/people.ts` and `ui/lines.ts` it calls, and CON-42's pure module, split by concern under the 300-line limit; `Feed`, the actor that applies actions in order, holds the catch-up mark, and stops on a fault with `seq` kept.
- `Words.generated.swift` from `words.json`; `ci/pull-goldens.sh <table-commit>` with `SOURCE`.
- Two SwiftLint custom rules on `Sources/Screen`: imports only `Foundation` and `Seat`; no clock, random number, `URLSession`, `DispatchQueue` or `Task`.
- A weekly, non-gating `goldens-drift` job against nat20-table `main`.

Check: every checkpoint of every tape equal both ways on the ported keys, with Swift-only fields named in one allowlist; never ahead of the telling and never stuck behind it (the cut points, `unnarrated`, the next ask); the timings of #15 N3 and N4 reported: test, no model (SwiftPM, also on Linux).

## Status

done. Written 2026-12-04 after Stas merged nat20-app #13 (design), #14 (spec) and #15 (system design).
Landed in nat20-app #17 (2026-12-04): every checkpoint of the five tapes equal both ways at table `0157c6b`, the Swift-only allowlist empty; `Feed` holds the `hello.seq` mark (a refused `hello` shows at once) and stops on a fault; `Words.generated.swift` carries plural forms, closed sets and missing values (this repo's `words.json`, CON-42); SwiftLint rules `screen_pure_imports` and `screen_no_world`; the weekly `goldens-drift` job (needs the `TABLE_READ_TOKEN` secret, Stas sets it). Not yet ported: `placed`, a roll's sentence, which CON-29 (PR 5) brings. Goldens move to `main` in nat20-app #19.
