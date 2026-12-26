#!/usr/bin/env bash
# The licences the app must show for its Rust half (Rule 7, CON-102): every crate linked into
# crates/nat20-phone with its licence's own text, read from the crates themselves at the versions in
# Cargo.lock. The entries stand apart by a line of 80 `=`. Usage: tools/phone-lib/licences.sh <file>
set -euo pipefail
out="${1:?usage: tools/phone-lib/licences.sh <file>}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
tool="$root/target/cargo-about"
cargo install cargo-about --version 0.9.3 --locked --features cli --root "$tool"
"$tool/bin/cargo-about" generate --locked --fail -m "$root/crates/nat20-phone/Cargo.toml" \
  -c "$root/tools/phone-lib/about.toml" "$root/tools/phone-lib/licences.hbs" -o "$out"
