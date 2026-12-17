#!/usr/bin/env bash
# Builds the iroh spike for a real iPhone and installs it (decision 0142, design §7). Run on the
# Mac from this folder: ./build-ios.sh. Needs rustup, Xcode, xcodegen and a paired phone.
set -euo pipefail
cd "$(dirname "$0")"
rustup target add aarch64-apple-ios >/dev/null
IPHONEOS_DEPLOYMENT_TARGET=26.0 cargo build --release --lib --target aarch64-apple-ios
ls -l target/aarch64-apple-ios/release/libiroh_spike.a
cargo build --release --bin table --bin phone
local_cfg="$HOME/Code/nat20-app/ios/FinePrint/Local.xcconfig"
[[ -f ios/Local.xcconfig || ! -f "$local_cfg" ]] || cp "$local_cfg" ios/Local.xcconfig
(cd ios && xcodegen generate --quiet)
xcodebuild -project ios/IrohSpike.xcodeproj -scheme IrohSpike -configuration Release \
  -destination 'generic/platform=iOS' -derivedDataPath ios/build -allowProvisioningUpdates \
  build | tail -3
app="ios/build/Build/Products/Release-iphoneos/IrohSpike.app"
du -sh "$app"
# The paired phone's identifier: the UUID-shaped field of the first available iPhone row.
device="$(xcrun devicectl list devices 2>/dev/null | grep -i iphone | grep -iw available \
  | grep -oE '[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}' | head -1 || true)"
if [[ -n "$device" ]]; then
  xcrun devicectl device install app --device "$device" "$app"
else
  echo "No paired iPhone found: install $app from Xcode."
fi
