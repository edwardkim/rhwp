#!/usr/bin/env bash
# Verify the source example with a Native Skia library from the same checkout.
set -euo pipefail

if [[ $# != 1 || ! -d $1 ]]; then
    printf 'Usage: %s /path/to/native-library-directory\n' "$0" >&2
    exit 2
fi
lib_dir=$(cd -- "$1" && pwd -P)
root=$(cd -- "$(dirname -- "$0")/../.." && pwd -P)
cd "$root"
case $(uname -s) in
    Darwin) library="$lib_dir/librhwp_native_ffi.dylib" ;;
    Linux)
        library="$lib_dir/librhwp_native_ffi.so"
        if [[ ! -r ttfs/opensource/NotoSansKR-Regular.ttf ]]; then
            echo 'Missing test font: ttfs/opensource/NotoSansKR-Regular.ttf' >&2
            exit 2
        fi
        export FONTCONFIG_FILE="$root/apps/AppKit/Tests/fonts.conf"
        ;;
    *) echo "Run the AppKit checks on macOS or Linux." >&2; exit 2 ;;
esac
if [[ ! -f $library ]]; then
    printf 'Missing Native Skia library: %s\n' "$library" >&2
    exit 2
fi

export RHWP_QUICKLOOK_HWP="$root/samples/nested_tac_table_wrap.hwp"
export RHWP_QUICKLOOK_HWPX="$root/samples/issue5599_oracle/3191107_leave_request_form.hwpx"
link=(-Xlinker -L -Xlinker "$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")
(
    if [[ $(uname -s) == Darwin ]]; then
        export DYLD_LIBRARY_PATH="$lib_dir${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
    fi
    swift test --package-path bindings/swift "${link[@]}"
    swift test --package-path apps/AppKit "${link[@]}"
)

if [[ $(uname -s) == Darwin ]]; then
    mkdir -p output
    tmp=$(mktemp -d "$root/output/appkit-check.XXXXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    apps/AppKit/build-app.sh "$library" "$tmp/Viewer.app"
    test ! -e "$tmp/Viewer.app/Contents/PlugIns"
    app="$tmp/Viewer.app/Contents/MacOS/RhwpAppKit"
    apps/AppKit/build-app.sh --with-quicklook "$library" "$tmp/Finder.app"
    for name in Preview Thumbnail; do
        test -x "$tmp/Finder.app/Contents/PlugIns/RHWP$name.appex/Contents/MacOS/RHWP$name"
    done
else
    swift build --package-path apps/AppKit "${link[@]}"
    app="$(swift build --package-path apps/AppKit --show-bin-path)/RhwpAppKit"
fi
"$app" --smoke "$RHWP_QUICKLOOK_HWP" "$RHWP_QUICKLOOK_HWPX"
"$app" --editor-smoke "$RHWP_QUICKLOOK_HWPX"
