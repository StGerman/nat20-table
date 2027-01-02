#!/usr/bin/env bash
# Builds the cloud's image from this commit on Fly's builder and puts the lobby on it (CON-77).
# New games start from it; games that run keep the image they started with. The image lies with
# nat20-tables, the one app the lobby's token opens, since a token of one app pulls no other app's
# image. A lobby that does not answer on the new image goes back to the one before. By hand:
# `deploy.sh registry.fly.io/nat20-tables:<an earlier label>` (`fly releases --image -a nat20-lobby`).
# `.github/workflows/cloud.yml` runs it for every merge (CON-167).
set -euo pipefail
cd "$(dirname "$0")/../../.."

# The image the lobby runs, or nothing before the first deploy.
runs() {
  fly machine list --app nat20-lobby --json |
    jq -r '.[0].image_ref // empty | "\(.registry)/\(.repository):\(.tag)"'
}
put() {
  fly deploy . --config deploy/fly/lobby/fly.toml --ha=false --strategy immediate --image "$1"
}
answers() {
  curl -fsS --retry 10 --retry-all-errors --retry-delay 3 --max-time 20 -o /dev/null \
    https://nat20-lobby.fly.dev/nonce
}

if [ $# -eq 1 ]; then
  put "$1"
  answers
  exit
fi
if [ -n "$(git status --porcelain)" ]; then
  echo "deploy.sh: this checkout has changes; the image has to be of one commit." >&2
  exit 1
fi
if [ "$(git rev-parse --is-shallow-repository)" = true ]; then
  echo "deploy.sh: this clone is shallow; the build number counts the whole history." >&2
  exit 1
fi
before="$(runs)"
label="$(git rev-parse --short=12 HEAD)-$(date -u +%Y%m%d%H%M)"
fly deploy . --config deploy/fly/lobby/fly.toml --app nat20-tables --build-only --push --remote-only \
  --dockerfile deploy/fly/lobby/Dockerfile --image-label "$label"
if put "registry.fly.io/nat20-tables:$label" && answers; then
  exit
fi
echo "deploy.sh: the lobby does not answer on $label." >&2
if [ -n "$before" ]; then
  echo "deploy.sh: back to $before." >&2
  put "$before"
  answers
fi
exit 1
