---
type: Task
id: CON-64
title: "Generations, continuous deployment and the live-table test"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §2.6 and §2.8 to §2.9: `nat20 serve --generation <P>` (tables on P in 7100-7199, `/admin` on P+100, ids `g<P>-t<k>`, `number()` changed with its test); 7020 handover on `drain` with the accounts file; the image built on every push to main after `ci-ok` and pushed to GHCR; `deploy.sh`, the Caddyfile and the reaper's systemd units, all kept in the repo under `deploy/host/` (CON-65's cloud-init only installs and places them); `server-<gen>.json` per generation and the CLI's `--gen` (newest by default); `NAT20_RUNS_CLONE` on the volume; Docker `--restart unless-stopped`, `/srv/nat20/current`, the reaper timer; the 24-hour limit and its update line; Caddy's static config with the port-range matcher and `lb_try_duration`. The test with no model: N live tables on recorded answers made fresh at the same commit, resident memory per table at the end of scene 1 (sets `--max-tables`), and each table's roll log equal to a single-table run's.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-e) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit rows 2, 6 and 8 (the deploy half). Builds on the Rust table after the cutover (CON-55, CON-56).
