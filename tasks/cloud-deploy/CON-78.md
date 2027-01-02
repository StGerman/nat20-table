---
type: Task
id: CON-78
title: "Fly apps and the AWS bucket, as code"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/cloud-host-fly-design.md` §2 to §4 and §8: `deploy/fly/lobby/` with the lobby's `fly.toml` (region `iad`, a volume for SQLite, scale to zero), the `nat20-tables` app and the daily wake, secrets set with `fly secrets`, none in the repo; `aws/` in StGerman/nat20-infra, in Terraform: one S3 bucket in `us-east-1` (private, encrypted, public access blocked), a key for the lobby alone that reads, writes, lists and deletes under `accounts/`, and an AWS budget alert. Stas runs both READMEs once in his accounts, and sets Fly's billing alert.

## Status

partial, 2027-01-02: done once from Stas's Mac at his word: the bucket, its user and key, the $10 AWS alert, both Fly apps and their secrets; https://nat20-lobby.fly.dev answers. Terraform and the first setup moved to the private repository StGerman/nat20-infra. Left: Fly's billing alert and a Machine limit above 3 (Stas), and one game on the real Fly and S3.

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-i); rewritten 2026-12-15 for decision 0141 (Fly Machines in `iad` and S3 in `us-east-1` replace one EC2 host). Exit row 8 (the host). Builds on the Rust table after the cutover (CON-55, CON-56).
