---
type: Task
id: CON-76
title: "Runs off the host: the upload queue"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.7: one queue task uploads ended run folders one at a time with `nat20-dev runs upload`'s code (secret scan first) to the private runs repo with a deploy key; `uploaded` and `held` markers; retries on a timer, 15 minutes doubling to 4 hours; a `flock` on `runs-repo.lock`, also taken by `nat20-dev runs upload`; `--runs-dir`; a full disk answers `host_busy`; held folders filled into `TableList.held` and listed by `nat20 ls`.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-d) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit row 3 (the upload half). Builds on the Rust table after the cutover (CON-55, CON-56).
