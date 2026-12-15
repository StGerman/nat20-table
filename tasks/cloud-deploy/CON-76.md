---
type: Task
id: CON-76
title: "Records off the game Machine: the S3 journal"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/cloud-host-fly-design.md` §2 and 0140 §7 (the authoritative and diagnostics levels): during play the game Machine writes its record in one chunk a wake under `accounts/<account>/<run>/` in S3, each chunk secret-scanned first (`nat20-dev runs upload`'s scan); the next wake starts only once the last chunk is in S3 or handed to the front; a refused chunk goes to the front's volume under `held/<account>/<run>/`, listed by `nat20 held` and never retried; an upload that still fails after about 30 seconds goes to the front's upload queue, which owns the retries; a Machine hands over anything unsent before it exits; the end writes `run.json` and a closing marker. Stas's own games still go to `nat20-runs`. Also the peak resident memory of a full adventure on one game Machine, which sets its size (512 MB to start).

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-d); rewritten 2026-12-15 for decision 0141 (records leave the Machine during play into S3 by account, not a Git upload queue at the end; spec R8). Exit row 3 (the record half). Builds on the Rust table after the cutover (CON-55, CON-56).
