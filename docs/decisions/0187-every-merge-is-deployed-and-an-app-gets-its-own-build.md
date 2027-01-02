# 0187. Every merge is deployed, and an app gets the newest build it can talk to

- **Status:** Accepted
- **Date:** 2027-01-02
- **Decided by:** Stas that fresh main goes out by itself (thread "Give friends the game through TestFlight", 10:50Z: «я хочу иметь автороллаут свежего мастера как итог»); how an app and a table of different ages get on, by Claude.

## Context

The app and the table refuse each other unless their wires have the same hashes. The seat's moved at least ten times in the five days before, and main takes 20 to 60 merges a day. A friend's app changes only when TestFlight brings a build. Deploying the newest table to everybody would lock friends out at the next change of a wire. Until now deploys went with an app release, by hand.

## Options

### A. Deploy by hand, with an app release
- Pro: nothing to build; app and table always fit.
- Con: a fix waits for an app build and for somebody's hand. Not what Stas asked for.

### B. Deploy every merge that leaves the wires as they are; the others wait for an app build
- Pro: no change to the lobby.
- Con: after one change of a wire every later fix waits too, which at two a day is nearly always. A friend who does not update at once is locked out when it goes.

### C. Deploy every merge, and give each app the newest build that speaks its wires
- Pro: fixes reach friends by themselves as long as the wires stand; an old app goes on playing on the last build that fits it. Machines already run any image, so it is a table in the lobby's book and one query parameter.
- Con: old images have to be kept, and a story played on a newer build can't go back to an older app.

### D. Loosen the check: the app and the table accept additive changes
- Pro: what every client of the engine's contract does (CLAUDE.md Rule 2).
- Con: both ends' readers and the phone's runtime would have to be proven for every pair of builds. Worth doing once the wires settle; not before the first friend.

## Decision

C. It gives Stas the rollout he asked for and never locks a friend out, for the smallest change.

## Consequences

`POST /open?wires=` and `other_build` in the lobby's contract; `.github/workflows/cloud.yml`, with a token that reaches the two apps and nothing else; one Machine that never runs for each older set of wires still in use, which counts toward Fly's limit. A merge to main is a change to production, so a broken main reaches new games within the hour: `ci` is the gate, and the image loads every adventure before it is used.

## Revisit when

The wires hold for a month (then D), or a friend meets `other_build` for a reason an update does not cure.

## Sources

`docs/design/cloud-host-fly-design.md` §4; task CON-167; how long Fly keeps an image: https://community.fly.io/t/psa-new-doc-about-image-longevity-and-reusability/24921.
