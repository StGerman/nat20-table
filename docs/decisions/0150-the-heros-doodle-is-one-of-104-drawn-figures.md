# 0150. The hero's doodle is one of 104 figures drawn beforehand, sent to the page as art

- **Status:** Accepted
- **Date:** 2026-12-19
- **Decided by:** Stas asked for the doodles (thread "Own hero", 2026-12-18 23:36Z: «нам надо сгенерировать дудлы на каждое сочетание расса + класс») and steered the drawing round by round through 2026-12-19. How the figures reach the page was the thread's proposal, which he accepted with his `/lgtm` on table #875 (2026-12-19 22:04Z), and the final figures with his words of 21:51Z («Ряд Б там где он есть. Новые генерации не нужны»).

## Context

Design §4.6 put "a silhouette per trade" on the hero's page until the drawn face arrives at the quay gate. On the bare page of the arrivals book Stas asked instead for a doodle for every people and trade, and then for he and she apart. The figures were drawn on 2026-12-19: 26 sheets of four (one hero, four trades), cut into 104 transparent figures; every round, prompt and original is kept in nat20-studio's `references/hero-doodles/` (studio #9, #10). The whole set cost about $10.

Facts checked: the book's page (`BookPage`) carries each field's written words in the run's language, not ids, and the pronoun may be the player's own words; the seat already fetches pictures by the art route, only once its own events have named the file; Klein draws one figure differently every time, so a figure drawn at the table would not be the one Stas saw.

## Options

### A. A fixed set in the studio, and the page carries the figure's art path
- Pro: the table picks from what the book holds; the app only draws what it is told, as it does a portrait; no species or trade id on the wire; a new people adds files, not app code; the figures stay writers' content under the studio's licence.
- Con: one additive field on the book's page and a line in the art gate.

### B. A fixed set bundled in the app, picked by ids on the wire
- Pro: no fetch; the figure shows at once.
- Con: species, trade and pronoun ids become part of the seat wire for one picture; the app repo holds writers' content; a new people needs an app release.

### C. A figure drawn at the table for each hero
- Pro: it could follow the entry's own words.
- Con: a model call and a wait in the middle of the visit; about one take in three goes wrong and nobody is there to throw it out; the face at the quay gate already is the drawing made for this hero.

### D. Keep the silhouette per trade
- Pro: nothing to build.
- Con: not what Stas asked for; four outlines say nothing of the thirteen peoples.

## Decision

A. The doodle is content the table picks and names; the page stays a reader of what it is sent.

## Consequences

Design §4.6 says where the doodle stands and that it is not the hero's face; row E19 lists the three PRs. A hero spoken of as "they" takes one of the two figures by the hero's name, since only he and she were drawn. The drawn face (decision 0143) is unchanged and still owed.

## Revisit when

A third pronoun gets figures of its own, or the figure should follow the entry's words.
