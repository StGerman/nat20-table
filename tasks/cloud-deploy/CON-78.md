---
type: Task
id: CON-78
title: "Fly apps and the AWS bucket, as code"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/cloud-host-fly-design.md` §2 to §4 and §8: `deploy/fly/` with the front's `fly.toml` (region `iad`, a volume for SQLite and the held and queued chunks, scale to zero), the `nat20-tables` app and the reconciler's schedule, secrets set with `fly secrets`, none in the repo; `deploy/aws/` in Terraform: one S3 bucket in `us-east-1` (private, encrypted, public access blocked), a key for the game Machines that can only write under `accounts/`, a key for the front that can also list and delete, and an AWS budget alert. Stas runs `terraform apply` and `fly launch` once in his accounts, and sets Fly's monthly spending limit and alert.

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-i); rewritten 2026-12-15 for decision 0141 (Fly Machines in `iad` and S3 in `us-east-1` replace one EC2 host). Exit row 8 (the host). Builds on the Rust table after the cutover (CON-55, CON-56).
