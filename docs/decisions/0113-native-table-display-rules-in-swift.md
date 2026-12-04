# 0113. The native table builds its own screen in Swift; the page is the port's oracle, then frozen

- **Status:** Proposed
- **Date:** 2026-12-04
- **Decided by:** Stas. In the thread "Design the picture book in SwiftUI", 2026-12-04 06:38Z, question 1 of nat20-app #13 §15: the phone makes the screen, with the page's reducer ported to Swift (Claude had recommended the table). In the thread "Write the picture book system design", 2026-12-04 13:32Z, two cards: "Swift first, page frozen" and "Play CON-37 now, delete in PR 4". Accepted on merge.
- **Supersedes in part:** [0093](0093-swiftui-shell-over-the-page.md): the shell over the page, and its rule that Swift holds no game logic.

## Context

0093 chose a SwiftUI shell over the page (its option B): SwiftUI draws the controls, the page holds every game rule, and "the shell must stay free of game logic: no rule, no intent built in Swift". It rejected a fully native client (its option C) because the reducer, the story, the lenses and the sheet would be written again in Swift. Its "revisit when" foresaw C for a view that reads as a web page, with the page kept as its test harness.

Since then Stas made the party map's first client native SwiftUI (decision 0106, 2026-12-03) and, on 2026-12-04, the whole table: Story, Who's where, Map and People as native screens (nat20-app #13, product spec nat20-app #14, system design nat20-app #15). A native table needs the page's display rules to run somewhere: other creatures' engine lines held until the Narrator tells them, nobody dead before the story says so, the player's own roll on the stage first, rolls placed inside sentences, the dock, the lens, label placement and the sheet. Today they are `game/src/page/reduce.ts` (618 lines), `chrome.ts` (267), `labels.ts` (108) and rules inside `app.ts`.

This record changes no message of the seat wire (decision 0090): the app speaks the run's messages as the page does, at `WIRE_VERSION` 1 as the code has it today. The lobby messages planned as seat wire v2 (decision 0100, CON-32) are neither added nor removed here. The table on the Mac still runs the loop and the engine and composes every model call; the phone carries the calls (decision 0105, variant 4a).

## Options

### A. The table makes the screen
The table runs the reducer it has and sends finished screens; Swift only draws them.
- Pro: one copy of the rules, where its tests already are; never showing a line before it is told stays structural, since a held line never leaves the Mac; 0093's rule holds.
- Con: a new kind of frame on the seat wire, and every older app refused until updated; a loop on the phone later (4b) would need a Swift reducer anyway.

### B. The phone makes the screen, and the page stays the oracle for good
The reducer is ported to Swift, and every new screen feature is written in TypeScript first, recorded as golden screens, then ported.
- Pro: two independent copies check each other on every feature.
- Con: every rule is written twice, and once the phone and the Mac are native the second copy is in a page that no player uses.

### C. The phone makes the screen; the page is the oracle for the port, then frozen
The reducer is ported to Swift and must match the page's golden screens. After that, new screen features are written in Swift only, and the page gets none.
- Pro: each new rule is written once, in the client that is played; `Screen` is pure Swift on Foundation, so its tests also run on Linux in a cloud thread; a loop on the phone later would find the reducer already there.
- Con: a new rule is checked only by its own Swift tests; the browser seat (`--seat web`) stops gaining features; the ported rules live in two languages.

## Decision

C. Stas chose the phone over the table on 2026-12-04, and then Swift first over keeping the page as the oracle: once nobody plays on the page, writing a rule twice only checks a copy no one uses.

## Consequences

- **What 0093 loses:** the shell over the page, the rule that Swift holds no game logic and builds no intent, and the test that enforced it. The app builds the screen from the seat's events and builds the intents from the player's taps.
- **What 0093 keeps:** SwiftUI on the iPhone and the Mac, iOS 26 and macOS 26 as the floor, the seat wire's messages unchanged, the phone as a window and not the game, and the home-network guard on the seat.
- **Goldens.** A table script replays recorded seat traffic (`seat-wire.jsonl` plus the page's own actions) through the page's reducer and writes the screens; nat20-app's `Screen` must match them on every key they hold. A table PR that changes something the page already shows regenerates them (nat20-app #15 §6).
- **The page is frozen.** `page/reduce.ts`, `page/chrome.ts` and the pure module they gain take no new feature; fixes for the browser seat are still allowed. A new screen feature is a `table:` PR that sends the data and records a tape, then an `app:` PR that builds it.
- **The WebView leaves the app** in nat20-app's PR 4, after Stas plays CON-37 (the 4a exit) on today's app. There is no switch between the WebView and the native table.
- **Rule 3** is unchanged at the wire: the seat's events are made for this seat's viewer by the table. What moves to Swift is the order of the telling, held by the goldens for what is ported and by Swift tests for what is new. An untold map piece and the portrait of a person not yet met are never served by the table.
- **Rule 4** is unchanged: the app has no random number and no way to send a result.
- **Not decided here:** 4b, the agent loop on the device. Decision 0105 stands.
- CLAUDE.md's Architecture paragraph says what this record decides (this PR). The task rows come after nat20-app #13 and #15 are accepted; CON-38 then gains the page's `app=fineprint` mode and a `--seat-lan` table that no longer serves the page's files (until then the page's bundle serves every portrait with no token, so the art gate covers `/art` only), and loses `chromeOf` and its test.

## Revisit when

- A bug reaches the phone that a second copy of the rule would have caught, twice: then the page goes back to being the oracle for the rules involved (B).
- Someone needs the browser seat to play a feature only the app has: then that feature is ported to the page, or the page leaves.
- 4b is decided: the reducer then runs beside the loop on the device, and this record is read again with that design.

## Sources

- nat20-app #13 (`docs/picture-book-design.md` §4, §15), #14 (`docs/picture-book-spec.md` §5.8), #15 (`docs/picture-book-system-design.md` §6, §9).
- Decisions 0090, 0093, 0105, 0106.
- `game/src/page/reduce.ts`, `chrome.ts`, `labels.ts`, `app.ts`; `game/src/seat-wire/messages.ts`.
