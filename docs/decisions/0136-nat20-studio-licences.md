# 0136. nat20-studio: content under CC BY-NC 4.0, tools under MIT, and a commercial grant in the contribution terms

- **Status:** Proposed; answers the three open points of [0127](0127-writers-content-in-nat20-studio.md)
- **Date:** 2026-12-12
- **Decided by:** Stas, thread "Move writers' content to nat20-studio", 2026-12-12: «Fine Print возможно планирует брать деньги» (18:22Z) on point 3, and «Да ок» (18:24Z) to Claude's question whether the licence's name is CC BY-NC 4.0 for text and pictures and MIT for the tools. Claude proposed both names and the shape of the contribution terms. Merging accepts the three answers.

## Context

Decision 0127 sends the writers' content to a public repository, nat20-studio, whose content does not allow commercial use, and left three points open: the licence's name, the licence of the tools that move with the content (the map generator, scripts), and whether Fine Print will ever take money.

- A licence binds the people who receive the work, not its author. Our own text and pictures can be sold by the project under any public licence.
- An outside contribution is its author's. If it arrives under a non-commercial licence and nothing else, the project cannot take money for a game that holds it without asking that author. Terms of contribution cannot be added afterwards without asking each author.
- Rule 7 keeps share-alike data out of what we ship.

## Options

### A. CC BY-NC 4.0 for content, MIT for tools, a commercial grant to the project in the contribution terms
- Pro: says what Stas asked for (public, no commercial use) and nothing more; other people may adapt and translate; the tools stay under the licence of all our other code; the project keeps the right to take money.
- Con: two licences in one repository, so each folder has to say which one covers it; every outside contributor has to agree to the grant.

### B. CC BY-NC-SA 4.0 for content
- Pro: an adaptation stays open under the same terms.
- Con: a share-alike term, which Rule 7 keeps out of what we ship; an adaptation could not be mixed with material under other terms.

### C. CC BY-NC-ND 4.0 for content
- Pro: nobody publishes a changed copy.
- Con: forbids the translations and adaptations a writers' repository exists to invite.

### D. A non-commercial licence for the tools too
- Pro: one licence for the whole repository.
- Con: a non-commercial licence is not an open-source one; the map generator would be the only code of ours under other terms than MIT.

## Decision

A.

- **Content** in nat20-studio (text, records, pictures, the map's drawings, the bible) is published under CC BY-NC 4.0.
- **Tools** in nat20-studio (the map generator, scripts) are under MIT, as the code here is.
- **Contribution terms**, from the first outside pull request: the author keeps the copyright; the contribution is published under the licence of the folder it lands in; and the author gives the project a separate, non-exclusive, lasting right to use the contribution in Fine Print, commercially included. The terms stand in studio's `CONTRIBUTING.md`, and its pull request template has the author confirm them. No outside contribution merges without that.

## Consequences

- nat20-studio may be public from the day it is created: the three points decision 0127 waited for are answered.
- CON-60 writes studio's licence files (which folder is under which licence), its `CONTRIBUTING.md` and pull request template, and keeps the SRD 5.2.1 attribution with the content.
- Copies already published in this repository under CC-BY-4.0 stay under it, as decision 0127 says.
- The contribution terms here are our own wording, not a lawyer's. Before Fine Print first takes money, a lawyer reads them, and the terms of the models that made the pictures are checked for commercial use; neither has been done.

## Revisit when

Fine Print is about to take money, or the first outside writer objects to the grant: then the terms' wording is settled with a lawyer. Or a contributor needs share-alike for their own work: then option B is weighed again for that work only.

## Sources

Decision 0127 (its open points and consequences); `NOTICE.md`; CLAUDE.md Rule 7; Creative Commons, Attribution-NonCommercial 4.0 International, https://creativecommons.org/licenses/by-nc/4.0/.
