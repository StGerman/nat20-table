---
type: Task
id: CON-65
title: "The host on AWS by Terraform"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: Design §3: `deploy/terraform/` with one EC2 instance (Arm, 2 vCPU, 4 GB), an Elastic IP, a security group (443 and 80 open, 22 for Stas only), an EBS volume for `runs/` and `~/.nat20`, the DNS record; cloud-init installs Docker and Caddy, mounts the volume, and places CON-64's `deploy/host/` files (`deploy.sh`, the Caddyfile, the reaper units); secrets in SSM Parameter Store, none in state or the repo. Stas runs `terraform apply` once in his account (about 1 to 2 h with the domain and the Sign in with Apple service id).

## Status

todo. Written 2026-12-12 from `docs/scope/cloud-deploy-scope.md` §9 (CON-i) and `docs/design/cloud-deploy-design.md`, decision 0128 (table #718, merged after Stas's `/lgtm`). Exit row 8 (the host). Builds on the Rust table after the cutover (CON-55, CON-56).
