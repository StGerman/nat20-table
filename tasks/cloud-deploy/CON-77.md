---
type: Task
id: CON-77
title: "A Fly Machine per game, deploys that keep games, and the deploy test"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/cloud-host-fly-design.md` §1 and §4: `nat20 serve` in a front mode that Fly starts on a request and stops when idle; `/open` creates one game Machine in the separate app `nat20-tables` from the image pinned by digest that is current at `/open`; the front answers `fly-replay` to the game's Machine for the link and every reconnect, by table id; a merge to main after `ci-ok` builds the image, pushes it to Fly's registry, records its digest and `fly deploy`s only the front with that digest as the image for new games; game Machines are never updated in place and keep their build and pack version until they end. The image carries the writers' content at the commit its `content.lock` names: the build runs `cargo run -p xtask -- studio` and copies `studio/` without `.git` beside the binary, with that commit in `studio/COMMIT` for `run.json` (CON-60 design §7). A test with no model against a fake Machines API: `/open` creates a Machine with the current digest, a later deploy changes the digest for new games only, a reconnect routes to the same Machine.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-e); rewritten 2026-12-15 for decision 0141 (a Fly Machine per game pinned by digest replaces generations, Caddy and the 24-hour limit). Exit rows 2, 6 and 8 (the deploy half). Builds on the Rust table after the cutover (CON-55, CON-56).

Amended 2026-12-17 by decision 0142: the seat and agent routes reach the game Machine over iroh (CON-104), so `fly-replay` keeps only what is still HTTP.
