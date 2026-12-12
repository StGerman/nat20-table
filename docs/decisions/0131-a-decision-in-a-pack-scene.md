# 0131. A pack scene may carry a decision, in a pack with or without a campaign

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Lev Neiman proposes option A in `docs/design/the-godmother-system-design.md` §5.1. Stas decides; the merge is his yes.
- **Replaces:** [0096](0096-a-scenes-card-in-a-site-pack.md), Proposed and never accepted, written for deck cards.
- **Touches:** [0075](0075-site-pack-joins-world-memory.md), whose "Revisit when" this is; [0109](0109-cards-become-scenes.md) and [0124](0124-drawn-scenes-without-a-deck.md), whose decision it uses outside a draw.

## Context

The Godmother's scope has the company decide about Nell Hale at dawn, by vote with the human first, and asks how a promise in scene 4 becomes a deed that is not on the Narrator's word alone (`docs/scope/the-godmother-scope.md` §2 item 7, §6 questions 2 and 15). Facts checked on main 5cecc6a:

- The pack is a site pack, like *The Silent Mill*: `adventure.json` with `site`, no `campaign.json`.
- A text scene writes a deed from a typed check, a fight's end or a death (decision 0115). A choice with no roll needs a decision.
- The decision exists in design only for a drawn scene: `put_decision` "moves `drawn` to `pending`" in a campaign's deck state (cards-become-scenes design §11). API-64 and ENG-52 are todo; no `put_decision` is on main.
- That design's §3 rule 6 already allows "a scene that has a company decision with costs" without a draw, and its §6 makes `decision` an optional block of any scene. Nothing says who opens such a question or how it is put where there is no campaign.
- The server's card code names the campaign on 85 lines of `session/cards.rs` today; ENG-52 rewrites it.
- A site session already holds a world memory (ENG-44), which is where a choice's `remember` would write.

## Options

### A. A pack scene's header carries one `decision`; it is put in any session (proposed)
The question is open from the scene's load. The Narrator puts it when an act would settle it, and the table puts it first when the party proposes to leave the scene or the Narrator calls `end_adventure`; `load_scene` and `end_adventure` are refused while it is open or pending. (`end_adventure` was added on 2026-12-12, on a review finding: the dawn is the pack's last scene, no `load_scene` follows it, and the table's `end_adventure` on main checks only for a fight and for the last scene, so the decision could have been skipped. It is the table's tool and changes nothing on the wire.) The seats vote as at any decision, the human first (0062), a tie to the human. In a site session its effects may only `remember`, `check` and `pay`. A scene with a decision has no `on_end` and no `held`.
- Pro: the decision is made where the story puts it, at dawn, by the people who fought.
- Pro: to a seat it is the same panel and the same vote as on the road.
- Pro: if ENG-52 holds the open question in the session and not in the campaign, it costs a few lines there.
- Con: built after ENG-52, it is a PR of its own in code written for a campaign.
- Con: `new_session` must name the human for a site session, for the tie.

### B. The pack becomes a campaign pack
- Pro: every card command works as written.
- Con: a contract, a wagon, a road and a purse the story does not have; the Mill would stay the only site pack.

### C. No decision in the pack; it waits on the road
The dawn ends without it, and a Wendford drawn scene on the next contract asks what was done with Nell. The promise becomes a typed check.
- Pro: no engine work beyond cards-become-scenes.
- Con: the party decides about a person a contract after it last saw her, and the promise's choice is the Narrator's reading of the table.

### D. Every choice as a typed check
- Con: a check rolls; it cannot ask. "Which promise" and "where Nell goes" have no roll.

## Decision

Proposed: A. C is the cut if ENG-52 cannot take the goal.

## Consequences

- Contract, additive, on API-64's types (design §8): `load_scene.decision`; `put_decision` accepted in a site session; `new_session.human`; reject reason `decision_open` on `load_scene`. Views are the drawn scene's: the panel is in no player view until the decision is put.
- Load refusals: a pack scene with a `decision` and an `on_end` or `held`; in a site pack, an effect other than `remember`, `check` or `pay`.
- A choice keeps `if` and `unless`. A decision with no eligible choice is never open.
- A person who dies in a site session is marked dead in the site memory's people.
- Uses in the Godmother: scene 2 (the way in), scene 4 (the promise), scene 6 (the dawn).
- Own move at the decision is not offered (0124).

## Revisit when

- ENG-52 lands with the question held by the campaign: then this is priced as its own PR, or C is taken.
- A trace shows the table putting most pack decisions by the forced proposal to leave, not by the Narrator: then the `problem` texts are not being told.

## Sources

- `docs/design/the-godmother-system-design.md` §3 questions 2 and 15, §5.1, §8; `docs/design/cards-become-scenes-design.md` §3, §6, §8, §11.
- `crates/nat20-api-server/src/session/cards.rs`, `campaign.rs` (`SiteWorld`); `tasks/cards-become-scenes/API-64.md`, `ENG-52.md`.
