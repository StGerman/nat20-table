---
type: Task
id: CON-76
title: "Records off the game Machine: the S3 journal"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/cloud-host-fly-design.md` §2: after every save the game's Machine puts what its run folder gained into S3 under `accounts/<account>/<story>/<opening>/`, each credential in it masked first; the game never waits for S3, and a piece it did not take goes with the next; the Machine has no key to the bucket, only a form for its own folder; the last piece goes before the Machine does. Stas's own games still go to `nat20-runs`. Also the peak resident memory of a full adventure on one game Machine, which sets its size (512 MB to start).

## Status

partial, 2027-01-01: the pieces (`crates/nat20-lobby/src/pieces.rs`), what signs for S3 (`s3.rs`, checked against AWS's own example) and the masking (`crates/nat20-table/src/secrets.rs`), tested against a pretended S3. Left: one game on the real bucket (with CON-78), its peak memory on Fly, and a command that lays a story's pieces down for Stas to read.

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-d); rewritten 2026-12-15 for decision 0141 (records leave the Machine during play into S3 by account, not a Git upload queue at the end; spec R8). Exit row 3 (the record half). Builds on the Rust table after the cutover (CON-55, CON-56).
