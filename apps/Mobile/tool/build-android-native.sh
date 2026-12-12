#!/usr/bin/env bash
set -euo pipefail

app_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
repo_dir=$(cd -- "$app_dir/../.." && pwd -P)
native_dir=${RHWP_ANDROID_JNI_LIBS:-$app_dir/build/android-native/jniLibs}
expected_core=$(<"$app_dir/tool/android-native-core.rev")
if [[ -n ${RHWP_ANDROID_CORE_SOURCE:-} ]]; then
    core_source=$RHWP_ANDROID_CORE_SOURCE
else
    core_source=$(python3 "$app_dir/tool/prepare_android_core.py" "$repo_dir" "$expected_core")
fi
if ! core_dir=$(git -C "$core_source" rev-parse --show-toplevel 2>/dev/null) ||
   [[ $(git -C "$core_dir" rev-parse HEAD) != "$expected_core" ]]; then
    printf 'This Android app requires Native core %s. From the app repository root, run:\n' "$expected_core" >&2
    printf '  git worktree add --detach ../rhwp-android-core %s\n' "$expected_core" >&2
    printf '  export RHWP_ANDROID_CORE_SOURCE=%q\n' "$(dirname -- "$repo_dir")/rhwp-android-core" >&2
    exit 2
fi
if ! git -C "$core_dir" diff --quiet --no-ext-diff HEAD --; then
    printf 'The Android Native core checkout has tracked changes: %s\n' "$core_dir" >&2
    exit 2
fi
target_dir=${CARGO_TARGET_DIR:-$core_dir/target-local/android-native}
sdk_dir=${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}
ndk_version=30.0.16248370
ndk_dir=${ANDROID_NDK_HOME:-${sdk_dir:+$sdk_dir/ndk/$ndk_version}}

case $(uname -s) in
    Linux) host_tag=linux-x86_64 ;;
    Darwin) host_tag=darwin-x86_64 ;;
    *) printf 'Use a Linux or macOS host with the Android NDK.\n' >&2; exit 2 ;;
esac

if [[ ! -d $ndk_dir ]]; then
    printf 'Set ANDROID_SDK_ROOT or ANDROID_NDK_HOME to locate NDK %s.\n' "$ndk_version" >&2
    exit 2
fi
ndk_dir=$(cd -- "$ndk_dir" && pwd -P)
ndk_toolchain="$ndk_dir/toolchains/llvm/prebuilt/$host_tag"
readelf="$ndk_toolchain/bin/llvm-readelf"
if [[ ! -x $readelf ]]; then
    printf 'NDK LLVM tools for %s are missing.\n' "$host_tag" >&2
    exit 2
fi

if [[ $# -eq 0 ]]; then
    set -- arm64-v8a x86_64
fi
for abi in "$@"; do
    case "$abi" in
        arm64-v8a|x86_64) ;;
        *) printf 'Unknown ABI %s. Use arm64-v8a or x86_64.\n' "$abi" >&2; exit 2 ;;
    esac
done

mkdir -p -- "$native_dir" "$target_dir"
native_dir=$(cd -- "$native_dir" && pwd -P)
target_dir=$(cd -- "$target_dir" && pwd -P)
export ANDROID_NDK="$ndk_dir"

require_16k_alignment() {
    local library=$1 alignments alignment
    alignments=$("$readelf" --program-headers --wide "$library" | awk '$1 == "LOAD" { print $NF }')
    [[ -n $alignments ]] || return 1
    while IFS= read -r alignment; do
        if (( alignment < 16384 )); then
            printf '%s has a LOAD segment aligned below 16 KiB.\n' "$library" >&2
            return 1
        fi
    done <<< "$alignments"
}

build_abi() (
    abi=$1
    case "$abi" in
        arm64-v8a) rust_target=aarch64-linux-android ;;
        x86_64) rust_target=x86_64-linux-android ;;
    esac

    clang="$ndk_toolchain/bin/${rust_target}26-clang"
    if [[ ! -x $clang ]]; then
        printf 'NDK compiler missing for %s.\n' "$rust_target" >&2
        exit 2
    fi

    stage=$(mktemp -d "$native_dir/../.rhwp-$abi.XXXXXXXX")
    trap 'rm -rf -- "$stage"' EXIT
    owner="$stage/librhwp_flutter_owner.so"
    "$clang" -std=c11 -O2 -fPIC -Wall -Wextra -Werror -shared -pthread \
        -Wl,-soname,librhwp_flutter_owner.so -Wl,--no-undefined \
        "$repo_dir/bindings/Flutter/src/owner_dispatcher.c" \
        "$repo_dir/bindings/Flutter/src/android_raster.c" \
        "$repo_dir/bindings/Flutter/src/android_gpu.c" \
        -ldl -landroid -ljnigraphics -lEGL -o "$owner"
    require_16k_alignment "$owner"

    target_env=$(printf '%s' "$rust_target" | tr '[:lower:]-' '[:upper:]_')
    cc_env=${rust_target//-/_}
    cd -- "$core_dir"
    # Reject missing C++ runtime symbols from the prebuilt Skia archives at link time.
    env "CARGO_TARGET_${target_env}_LINKER=$clang" \
        "CC_${cc_env}=$clang" "CXX_${cc_env}=${clang}++" \
        "AR_${cc_env}=$ndk_toolchain/bin/llvm-ar" \
        "CARGO_TARGET_DIR=$target_dir" \
        cargo rustc --locked --release --target "$rust_target" \
            --config 'profile.release.lto="thin"' \
            --config 'profile.release.codegen-units=16' \
            -p rhwp-native-ffi --features native-skia-gl --lib --crate-type cdylib \
            -- -C link-arg=-Wl,--no-undefined

    native="$stage/librhwp_native_ffi.so"
    cp -- "$target_dir/$rust_target/release/librhwp_native_ffi.so" "$native"
    require_16k_alignment "$native"
    libraries=("$owner" "$native")
    dependencies=$("$readelf" --dynamic "$native")
    if [[ $dependencies == *'[libc++_shared.so]'* ]]; then
        cxx="$stage/libc++_shared.so"
        cp -- "$ndk_toolchain/sysroot/usr/lib/$rust_target/libc++_shared.so" "$cxx"
        require_16k_alignment "$cxx"
        libraries+=("$cxx")
    fi

    # Gradle also accepts prebuilt JNI directories. Bind each binary to the
    # checked core revision so an old APK input cannot silently be repackaged.
    local -a checksum
    if command -v sha256sum >/dev/null; then checksum=(sha256sum); else checksum=(shasum -a 256); fi
    (
        cd -- "$stage"
        printf '%s\n' "$expected_core"
        "${checksum[@]}" librhwp_flutter_owner.so librhwp_native_ffi.so
    ) > "$stage/core.sha256"
    mkdir -p -- "$native_dir/$abi"
    for library in "${libraries[@]}"; do
        mv -f -- "$library" "$native_dir/$abi/"
    done
    mv -f -- "$stage/core.sha256" "$native_dir/$abi.core.sha256"
    printf '%s\n' "$native_dir/$abi"
)

for abi in "$@"; do
    build_abi "$abi"
done
