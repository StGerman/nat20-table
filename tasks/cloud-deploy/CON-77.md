---
type: Task
id: CON-77
title: "A Fly Machine per game, deploys that keep games, and the deploy test"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/cloud-host-fly-design.md` §1 and §4: `nat20 lobby`, which Fly starts on a request and stops when idle; `/open` creates one game Machine (`nat20 game`) in the separate app `nat20-tables`, from the image the lobby itself runs; the Machine calls the lobby when a phone can sit down and when its story is put away (protocol §10.2); game Machines are never updated in place and keep their build and content until they end; one script builds the image of a commit and deploys only the lobby. The image carries the writers' content at the commit its `content.lock` names, with that commit in `studio/COMMIT` for `run.json` (CON-60 design §7). A test with no model against a fake Machines API: `/open` creates a Machine with the current image, a later deploy changes the image for new games only.

## Status

partial, 2027-01-01: `nat20 lobby` and `nat20 game`, the Machines made and stopped through Fly's API (`crates/nat20-lobby/src/fly.rs`, `machine.rs`), the image (`deploy/fly/lobby/Dockerfile`) and the deploy script. Tested with no model against a pretended Machines API whose Machines are real tables: a phone sits down at the link from `/open`, a later image is for new games only, a story is put away and its Machine is gone. Left: the first deploy on Fly (with CON-78), and the arrivals book on a Machine (CON-129).

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-e); rewritten 2026-12-15 for decision 0141 (a Fly Machine per game pinned by digest replaces generations, Caddy and the 24-hour limit). Exit rows 2, 6 and 8 (the deploy half). Builds on the Rust table after the cutover (CON-55, CON-56).

Amended 2026-12-17 by decision 0142: the seat and agent routes reach the game Machine over iroh (CON-104), so `fly-replay` keeps only what is still HTTP.
