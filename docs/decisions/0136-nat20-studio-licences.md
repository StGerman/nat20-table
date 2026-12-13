# 0136. nat20-studio: content under CC BY-NC 4.0, tools' code under MIT, and a commercial grant in the contribution terms

- **Status:** Proposed; answers the three open points of [0127](0127-writers-content-in-nat20-studio.md); supersedes in part [0011](0011-content-licensing.md) (outside contributions become a source)
- **Date:** 2026-12-12
- **Decided by:** Stas, thread "Move writers' content to nat20-studio", 2026-12-12: «Fine Print возможно планирует брать деньги» (18:22Z) on point 3, and «Да ок» (18:24Z) to Claude's question whether the licence's name is CC BY-NC 4.0 for text and pictures and MIT for the tools. Claude proposed both names and the shape of the contribution terms. Merging accepts the three answers.

## Context

Decision 0127 sends the writers' content to a public repository, nat20-studio, whose content does not allow commercial use, and left three points open: the licence's name, the licence of the tools that move with the content (the map generator, scripts), and whether Fine Print will ever take money.

- A licence binds the people who receive the work, not whoever holds its rights. What the project holds the rights to, it can sell under any public licence.
- An outside contribution is its author's. If it arrives under a non-commercial licence and nothing else, the project cannot take money for a game that holds it without asking that author. Terms of contribution cannot be added afterwards without asking each author.
- The map generator's folder holds more than code: fonts under the SIL Open Font License 1.1, which may not be put under another licence, and the map's drawings, which are content.

## Options

### A. CC BY-NC 4.0 for content, MIT for the tools' code, a commercial grant to the project in the contribution terms
- Pro: says what Stas asked for (public, no commercial use) and nothing more; other people may adapt and translate; the tools' code stays under the licence of all our other code; the project keeps the right to take money.
- Con: more than one licence in one repository, so each folder has to say which one covers it; every outside contributor has to agree to the grant.

### B. CC BY-NC-SA 4.0 for content
- Pro: an adaptation stays open under the same terms.
- Con: every adaptation must carry this same licence, which is more than Stas asked for and narrows what other people can do with one.

### C. CC BY-NC-ND 4.0 for content
- Pro: nobody publishes a changed copy.
- Con: forbids the translations and adaptations a writers' repository exists to invite.

### D. A non-commercial licence for the tools' code too
- Pro: one licence fewer in the repository.
- Con: a non-commercial licence is not an open-source one; the map generator would be the only code of ours under other terms than MIT.

## Decision

A.

- **Content** in nat20-studio (text, records, pictures, the bible, and the map's drawings wherever they sit) is published under CC BY-NC 4.0.
- **Tools' code** in nat20-studio (the map generator, scripts) is under MIT, as the code here is. The fonts beside it stay under the SIL Open Font License 1.1, each with its `OFL.txt`.
- **Contribution terms**, from the first outside pull request: the author keeps the copyright; the contribution is published under the licence of the folder it lands in; and the author gives the project a separate, non-exclusive, lasting right to use it as part of the game, commercially included. That right covers at least copying, changing, translating and distributing the contribution, and passing those rights on with the game. The terms stand in studio's `CONTRIBUTING.md`, and its pull request template has the author confirm them. No outside contribution merges without that.

## Consequences

- nat20-studio may be public from the day it is created: the three points decision 0127 waited for are answered.
- CON-60 writes studio's licence files (which folder is under which licence), its `CONTRIBUTING.md` and pull request template, and keeps `NOTICE.md`'s SRD attributions (5.2.1 and 5.1) with the content.
- This is the record decision 0011 asks for before a new source is used: an outside writer's contribution under these terms. CLAUDE.md Rule 7's list of sources gains that line in CON-60's PR.
- Copies already published in this repository keep the terms they were published under. Most of the content is under CC-BY-4.0: `NOTICE.md` names it for `pregens/`, `maps/`, `worlds/` (the world's portraits and the baked copies of the map's drawings among it), `scenarios/` and `lore/`, and decision 0104 for the map's doodles. The bible, the portraits in `game/src/page/portraits/` and the drawings' source files in `tools/mapgen/input/drawings/` carry no licence note of their own in this public repository, whose `LICENSE` is MIT. The new terms bind only what is first published in studio.
- Not done, and Stas's to order before Fine Print first takes money, with no task until then: a lawyer reads the contribution terms, which are our own wording; the terms of the models that made the pictures are checked for commercial use; and it is checked whether generated pictures and text are protected by copyright at all, since a licence restricts only what copyright covers.

## Revisit when

Fine Print is about to take money, or the first outside writer objects to the grant: then the terms' wording is settled with a lawyer. Or a contributor asks for share-alike on their own work: then option B is weighed again for that work only, and CLAUDE.md Rule 7 and decision 0011, which keep other people's share-alike data out of what we ship, would have to change first.

## Sources

Decisions 0011, 0104 and 0127 (its open points and consequences); `NOTICE.md`; CLAUDE.md Rule 7; `tools/mapgen/fonts/` and `tools/mapgen/input/drawings/`; Creative Commons, Attribution-NonCommercial 4.0 International, https://creativecommons.org/licenses/by-nc/4.0/; SIL Open Font License 1.1, https://openfontlicense.org/.
