#!/bin/bash
# The live rows E14, E15, E20 on the Mac: run-all.sh <bench checkout> <row> <n>...
# Its own NAT20_HOME and port, so the server the player uses is never touched.
set -u
here="$(cd "$(dirname "$0")" && pwd)"; repo="$1"; row="$2"; shift 2
export NAT20_HOME=/tmp/mill-live/home NAT20_STUDIO="/tmp/mill-live/st-$row" NAT20_BENCH_DIRECT=1
export LANGFUSE_PUBLIC_KEY= LANGFUSE_SECRET_KEY=
unset NAT20_BENCH_SURPRISE; [ "$row" = e14 ] && export NAT20_BENCH_SURPRISE=1
: "${NAT20_CHATGPT_TOKEN_FILE:?export the token file first}"
bin="${CARGO_TARGET_DIR:?}/release"; mkdir -p "$NAT20_HOME" /tmp/mill-live/out
rm -rf "$NAT20_STUDIO"; mkdir -p "$NAT20_STUDIO"
for d in bible characters lore scenarios worlds; do cp -R "$repo/studio/$d" "$NAT20_STUDIO/"; done
python3 "$here/scene.py" "$NAT20_STUDIO" "$row" || exit 1
"$bin/nat20" serve --local --port 0 --repo "$repo" > "/tmp/mill-live/out/serve-$row.log" 2>&1 & server=$!
trap 'kill $server 2>/dev/null' EXIT
sleep 6
for n in "$@"; do
  before="$(ls "$repo/runs" 2>/dev/null)"
  python3 "$here/drive.py" "$bin" "$row" "$n" 2>&1 | tee "/tmp/mill-live/out/$row-$n.txt"
  sleep 3
  new="$(comm -13 <(echo "$before" | sort) <(ls "$repo/runs" | sort) | tail -1)"
  [ -n "$new" ] && mv "$repo/runs/$new" "/tmp/mill-live/out/$row-$n"
done
