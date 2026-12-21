#!/usr/bin/env bash
set -euo pipefail

with_quicklook=false
if [[ ${1:-} == --with-quicklook ]]; then
    with_quicklook=true
    shift
fi
if [[ $# -ne 2 || $(uname -s) != Darwin ]]; then
    printf 'Usage on macOS: %s [--with-quicklook] /path/to/librhwp_native_ffi.dylib /path/to/RhwpAppKit.app\n' "$0" >&2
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

if [[ $with_quicklook == true ]]; then
    # Build only the non-UI Swift Native binding for the two extension executables.
    # Both extensions link the same dylib as the app through its containing bundle.
    quicklook="$scratch/quicklook"
    mkdir -p "$quicklook" "$bundle/Contents/PlugIns"
    sdk=$(xcrun --sdk macosx --show-sdk-path)
    swift_compiler=$(xcrun --sdk macosx --find swiftc)
    architecture=$(uname -m)
    c_module="$package_dir/../../bindings/swift/Sources/CRhwpNative"
    binding="$package_dir/../../bindings/swift/Sources/Rhwp"
    "$swift_compiler" -sdk "$sdk" -target "$architecture-apple-macosx12.0" -O \
        -parse-as-library -application-extension -emit-library -static -emit-module \
        -module-name Rhwp -emit-module-path "$quicklook/Rhwp.swiftmodule" \
        -I "$c_module" "$binding/Rhwp.swift" "$binding/RhwpNativeHost.swift" \
        -o "$quicklook/libRhwp.a"

    for extension in Preview Thumbnail; do
        module="RHWP$extension"
        appex="$bundle/Contents/PlugIns/$module.appex"
        mkdir -p "$appex/Contents/MacOS"
        cp "$package_dir/QuickLook/$extension-Info.plist" "$appex/Contents/Info.plist"
        "$swift_compiler" -sdk "$sdk" -target "$architecture-apple-macosx12.0" -O \
            -parse-as-library -application-extension -emit-executable -module-name "$module" \
            -I "$quicklook" -I "$c_module" -L "$quicklook" -lRhwp -L "$frameworks" \
            "$package_dir/Sources/RhwpAppKit/NativeViewer.swift" \
            "$package_dir/Sources/RhwpAppKit/DocumentFile.swift" \
            "$package_dir/Sources/RhwpAppKit/QuickLookRenderer.swift" \
            "$package_dir/QuickLook/${extension}Provider.swift" \
            -Xlinker -e -Xlinker _NSExtensionMain \
            -Xlinker -rpath -Xlinker '@executable_path/../../../../Frameworks' \
            -o "$appex/Contents/MacOS/$module"
        plutil -lint "$appex/Contents/Info.plist"
        otool -L "$appex/Contents/MacOS/$module" | grep -F '@rpath/librhwp_native_ffi.dylib'
        codesign --force --sign - --entitlements "$package_dir/QuickLook/QuickLook.entitlements" "$appex"
        codesign --verify --strict "$appex"
    done
fi

codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
if [[ -e $output || -L $output ]]; then
    printf 'The output path already exists.\n' >&2
    exit 2
fi
mv "$bundle" "$output"
printf '%s\n' "$output"
