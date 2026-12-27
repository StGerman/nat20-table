# 0170. A table's QR code says its link in capitals and Base32

- **Status:** Proposed
- **Date:** 2026-12-27
- **Decided by:** Stas, on this PR (table #1109).

## Context

A link that works from any network carries `peer`, `via` and `pass` (decision 0142) and is about 300 characters. Its code is 69 squares across in the terminal (error correction M) and 89 in the Mac's round code (H, for the hero in the middle). On 2026-12-27 Stas's iPhone read neither from the Mac's screen; a home link's round code, 61 squares, it reads. The app is already the only reader of our codes, and the printed link is also pasted and opened, so that form has to stay.

A QR code spends 8 bits on a letter of ordinary text and 5.5 on one of 45 signs: digits, capitals and `$%*+-./:` and the space. `?`, `&`, `=` and small letters are not among them.

## Options

Squares are for a link with a 15-digit address and our 24-byte pass, M then H.

### A. A second form for the code only: `FINEPRINT://T/…`, capitals, fields by place, Base32, our relay left out (recommended)
- Pro: 49 and 61, as coarse as a home link's. Nothing on a wire changes, and the link people see and paste stays readable and named.
- Con: two forms of one link, written and read in two repos. Fields by place can't be skipped or added freely: a new one goes at the end, or the head changes. An app older than nat20-app #154 can't read the code.

### B. The named query link, shortened: one-letter names, Base64 for the tokens, our relay left out
- Pro: one grammar, and a new field is one more name.
- Con: 53 and 69, still finer than the home code the phone is known to read. It is a second form all the same: an app before it doesn't know the short names.

### C. The code stays the home link; the phone learns `peer`, `via` and `pass` over the seat wire when it first sits down
- Pro: 61 squares with today's form, and the relay's pass is never in a picture.
- Con: a seat wire change, and the first sitting has to be on the Mac's own network. Whoever scans the code elsewhere, or on a Wi-Fi that keeps devices apart, has nothing.

### D. Draw the long link larger or with less correction
- Pro: no new form.
- Con: 69 squares was already too fine from the screen, and at less than H the round code can't have the hero in its middle.

## Decision

Proposed: A. The code is for a camera and the link is for people, so each has the form its reader needs. `contract/protocol.md` §10 has the format; `link::code` writes it, the app's `TableCode.swift` reads and writes it, and both repos' tests hold the same example. A link the short form can't say is drawn whole.

## Consequences

- The phone gets an app with #154 before the Mac draws the new code.
- Our relay's address is in the app too. A move of the relay needs an app that knows both, or the long code meanwhile.

## Revisit when

A link gets another field, the relay moves, or the iPhone still fails to read the 61-square code from the Mac's screen.
