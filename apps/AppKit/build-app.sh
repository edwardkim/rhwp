#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 || $(uname -s) != Darwin ]]; then
    printf 'Usage on macOS: %s /path/to/librhwp_native_ffi.dylib /path/to/RHWP.app\n' "$0" >&2
    exit 2
fi

package_dir=$(cd -- "$(dirname -- "$0")" && pwd -P)
library=$1
output=$2
if [[ ! -f $library || $output != *.app || -e $output || -L $output ]]; then
    printf 'Supply a Native dylib and a new .app path.\n' >&2
    exit 2
fi

output_parent=$(cd -- "$(dirname -- "$output")" && pwd -P)
output="$output_parent/$(basename -- "$output")"
scratch=$(mktemp -d "$output_parent/.rhwp-appkit.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT

bundle="$scratch/RHWP.app"
frameworks="$bundle/Contents/Frameworks"
mkdir -p "$frameworks" "$bundle/Contents/MacOS" "$bundle/Contents/Resources"

logo="$package_dir/../../assets/logo/logo-512.png"
icons="$scratch/RHWP.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$logo" --out "$icons/icon_${size}x${size}.png" >/dev/null
    retina=$((size * 2))
    sips -z "$retina" "$retina" "$logo" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$bundle/Contents/Resources/RHWP.icns"
cp "$library" "$frameworks/librhwp_native_ffi.dylib"
install_name_tool -id @rpath/librhwp_native_ffi.dylib "$frameworks/librhwp_native_ffi.dylib"
codesign --force --sign - "$frameworks/librhwp_native_ffi.dylib"

swift build --package-path "$package_dir" --scratch-path "$scratch/build" --configuration release \
    -Xlinker -L -Xlinker "$frameworks" -Xlinker -rpath -Xlinker '@executable_path/../Frameworks'
bin_dir=$(swift build --package-path "$package_dir" --scratch-path "$scratch/build" \
    --configuration release --show-bin-path)
cp "$bin_dir/RhwpAppKit" "$bundle/Contents/MacOS/"
cp "$package_dir/Info.plist" "$bundle/Contents/"
cp "$package_dir/../../LICENSE" "$package_dir/../../THIRD_PARTY.md" \
    "$package_dir/../../THIRD_PARTY_LICENSES.md" "$bundle/Contents/Resources/"
cp -R "$package_dir/../../licenses" "$bundle/Contents/Resources/"

plutil -lint "$bundle/Contents/Info.plist"
otool -L "$bundle/Contents/MacOS/RhwpAppKit" | grep -F '@rpath/librhwp_native_ffi.dylib'
codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
if [[ -e $output || -L $output ]]; then
    printf 'The output path already exists.\n' >&2
    exit 2
fi
mv "$bundle" "$output"
printf '%s\n' "$output"
