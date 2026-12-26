#!/usr/bin/env bash
# Builds what the Fine Print app links (CON-98): crates/nat20-phone for the iPhone, its simulator and
# the Mac, as one Nat20Phone.xcframework.zip in target/phone-lib/. Needs a Mac with Xcode and rustup.
# CI runs it in .github/workflows/phone-lib.yml; run by hand, it makes the same file.
set -euo pipefail
cd "$(dirname "$0")/../.."
out="$PWD/target/phone-lib"
rm -rf "$out"
mkdir -p "$out/headers"
cp generated/phone/Nat20Phone.h generated/phone/module.modulemap "$out/headers/"

# The app's own minimum (nat20-app, Package.swift).
export IPHONEOS_DEPLOYMENT_TARGET=26.0 MACOSX_DEPLOYMENT_TARGET=26.0
# A phone downloads this once with each app update, so size comes before the build's own time.
export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_OPT_LEVEL=s

slices=()
for target in aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin; do
  rustup target add "$target" >/dev/null
  cargo rustc --locked --release -p nat20-phone --lib --crate-type staticlib --target "$target"
  mkdir -p "$out/$target"
  cp "target/$target/release/libnat20_phone.a" "$out/$target/"
  xcrun strip -S "$out/$target/libnat20_phone.a"
  slices+=(-library "$out/$target/libnat20_phone.a" -headers "$out/headers")
done
xcodebuild -create-xcframework "${slices[@]}" -output "$out/Nat20Phone.xcframework"
# The licences of the crates inside travel with them: nat20-app takes this file for its Credits.
cargo run --locked -q -p xtask -- licences "$out/Nat20Phone.xcframework/licences.txt"

# The glue and the library together, as the app compiles them: Swift 6, no warnings.
sdk="$(xcrun --sdk iphoneos --show-sdk-path)"
xcrun swiftc -typecheck -swift-version 6 -warnings-as-errors -sdk "$sdk" -target arm64-apple-ios26.0 \
  -I "$out/headers" generated/phone/Nat20Phone.generated.swift tools/phone-lib/Hearers.swift

(cd "$out" && ditto -c -k --norsrc --keepParent Nat20Phone.xcframework Nat20Phone.xcframework.zip)
ls -l "$out"/*/libnat20_phone.a "$out/Nat20Phone.xcframework.zip"
shasum -a 256 "$out/Nat20Phone.xcframework.zip" | cut -d' ' -f1 >"$out/checksum"
cat "$out/checksum"
