#!/usr/bin/env bash
set -euo pipefail

if [[ $# == 1 && $1 == --help ]]; then
  echo "Usage: $0"
  echo 'Build the Rust/Skia XCFramework for an iPhone/iPad and the host simulator.'
  exit 0
fi
if [[ $# != 0 || $(uname -s) != Darwin ]]; then
  echo 'Run this script without arguments on a Mac with Xcode.' >&2
  exit 2
fi

case $(uname -m) in
  arm64) simulator=aarch64-apple-ios-sim ;;
  x86_64) simulator=x86_64-apple-ios ;;
  *) echo 'Unsupported Mac architecture.' >&2; exit 2 ;;
esac
device=aarch64-apple-ios
xcrun --sdk iphoneos --find clang >/dev/null
xcrun --sdk iphonesimulator --find clang >/dev/null

app=$(cd -- "$(dirname -- "$0")/.." && pwd -P)
repo=$(cd -- "$app/../.." && pwd -P)
cd "$repo"
target_dir=${CARGO_TARGET_DIR:-"$app/build/native-ios"}
case $target_dir in
  /*) ;;
  *) target_dir="$repo/$target_dir" ;;
esac
export CARGO_BUILD_BUILD_DIR=${CARGO_BUILD_BUILD_DIR:-"$target_dir/build"}
export IPHONEOS_DEPLOYMENT_TARGET=15.0
for target in "$device" "$simulator"; do
  cargo build --locked --release -p rhwp-native-ffi --features native-skia-metal \
    --target "$target" --target-dir "$target_dir"
done

frameworks="$app/ios/Frameworks"
mkdir -p "$frameworks"
staging=$(mktemp -d "$frameworks/.rhwp-native.XXXXXXXX")
artifact="$frameworks/RhwpNative.xcframework"
cleanup() {
  if [[ -d "$staging/previous" && ! -e "$artifact" ]]; then
    mv "$staging/previous" "$artifact" || return 1
  fi
  rm -rf -- "$staging"
}
trap cleanup EXIT
mkdir -p "$staging/Headers"
cp "$repo/bindings/swift/Sources/CRhwpNative/rhwp_native_ffi.h" "$staging/Headers/"
xcodebuild -create-xcframework \
  -library "$target_dir/$device/release/librhwp_native_ffi.a" -headers "$staging/Headers" \
  -library "$target_dir/$simulator/release/librhwp_native_ffi.a" -headers "$staging/Headers" \
  -output "$staging/RhwpNative.xcframework"
if [[ -L "$artifact" || ( -e "$artifact" && ! -f "$artifact/Info.plist" ) ]]; then
  echo "Unexpected content at $artifact" >&2
  exit 2
fi
if [[ -d "$artifact" ]]; then
  mv "$artifact" "$staging/previous"
fi
mv "$staging/RhwpNative.xcframework" "$artifact"
printf '%s\n' "$artifact"
