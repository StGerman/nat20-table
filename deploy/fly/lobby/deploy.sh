#!/usr/bin/env bash
# Builds the cloud's image from this commit on Fly's builder and puts the lobby on it (CON-77).
# New games start from it; games that run keep the image they started with. The image lies with
# nat20-tables, the one app the lobby's token opens, since a token of one app pulls no other app's
# image. To go back: `deploy.sh registry.fly.io/nat20-tables:<an earlier label>`
# (`fly releases --image -a nat20-lobby`).
set -euo pipefail
cd "$(dirname "$0")/../../.."

lobby=(fly deploy . --config deploy/fly/lobby/fly.toml --ha=false --strategy immediate)
if [ $# -eq 1 ]; then
  exec "${lobby[@]}" --image "$1"
fi
if [ -n "$(git status --porcelain)" ]; then
  echo "deploy.sh: this checkout has changes; the image has to be of one commit." >&2
  exit 1
fi
if [ "$(git rev-parse --is-shallow-repository)" = true ]; then
  echo "deploy.sh: this clone is shallow; the build number counts the whole history." >&2
  exit 1
fi
label="$(git rev-parse --short=12 HEAD)-$(date -u +%Y%m%d%H%M)"
fly deploy . --config deploy/fly/lobby/fly.toml --app nat20-tables --build-only --push --remote-only \
  --dockerfile deploy/fly/lobby/Dockerfile --image-label "$label"
exec "${lobby[@]}" --image "registry.fly.io/nat20-tables:$label"
