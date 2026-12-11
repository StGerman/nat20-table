---
type: Task
id: ENG-52
title: "Server and world crate: a draw loads its scene, the question stays open, a fight settles on its branch"
pri: P1
dest: Ours
size: L
state: todo
area: "1. API contract and server (E1 follow-ups)"
---

Design §8 and §15, PR 4. Today a card never enters the engine as a place.

Done means design §8 rules 2 to 5, 7, 9, 10 and 13 in `crates/nat20-world/src/deck.rs`, `travel.rs` and `crates/nat20-api-server/src/campaign.rs`, `session.rs`, `session/cards.rs`: the draw loads the drawn scene `<entry id>` as a text scene loads (decision 0124); the engine takes the world's and the pack's drawn-scene entries from the campaign's start (API-64) and no longer reads `deck/*.json`; an arrival draws before it loads; the scout looks at the draw and `scouted` holds to the decision; `travel`, `rest_night`, `pass_time`, `scout` refused while the question is open; a fight with a creature a choice's fight names settles on that branch at its end; `give` and `steal` with the scene's people refused with `DecisionOpen`; deeds keep the card ids; the engine refuses to start a campaign whose deck names a scene it was not given. Own move on a card goes from the engine (the own-move parts of `session/cards.rs` and `deck.rs`; Stas's card 2026-12-11 15:14Z); the vote at the decision stays (0062).

Check: exit rows 3, 5 and 7, the fixture `drawn_scene.jsonl` passing: test, no model.

Waits on: API-64 and MAP-42. From 2026-12-04: API-65 (decision 0115).

## Status

todo. Written 2026-11-28 from `docs/design/cards-become-scenes-design.md` §15, after Stas answered its §16 questions (2026-11-28). Price 38 to 40 USD; Stas's review about 0.75 h.

2026-12-04, decision 0115 (`docs/design/text-scenes-design.md`, table #599): rule 9's fight takes the choice's terms, not the Narrator's `start_fight` terms (text scenes design §3.4), and the draw loads the bare scene with its typed checks; people are the Narrator's (MAP-45). Repriced 40 to 43 USD (was 38 to 40); Stas's review unchanged.

2026-12-11, decision 0124 (Stas's card 14:51Z; folded into this milestone at his word 15:04Z, table #692): the deck comes from the drawn scenes at the campaign's start, not from deck files, and own move on a card goes; the vote stays. Built in Rust after the cutover (decision 0118).
