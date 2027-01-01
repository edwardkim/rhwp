#!/usr/bin/env sh
# wasm-pack passes extra arguments only to cargo build. Its earlier cargo
# metadata call can otherwise rewrite the workspace lockfile.
set -eu

# Studio 개발 서버는 wasm-pack 기본 출력인 pkg/를 읽는다.
# public/을 사용하는 배포 경로는 sync_studio_wasm.py를 명시적으로 호출한다.

# Opt-in WASM release experiment (#7473). Keep wasm-pack's packaging/wasm-opt
# pipeline and the default build unchanged. The mixed rlib+cdylib baseline does
# not run cross-crate LTO; cdylib alone would otherwise enable fat LTO.
case "${RHWP_WASM_CDYLIB_ONLY:-0}" in
  0|1) ;;
  *) echo "RHWP_WASM_CDYLIB_ONLY must be 0 or 1" >&2; exit 2 ;;
esac

real_cargo="${CARGO:-}"
if [ -z "${real_cargo}" ]; then
  real_cargo="$(command -v cargo)"
elif [ "${real_cargo#*/}" = "${real_cargo}" ]; then
  real_cargo="$(command -v "${real_cargo}")"
fi

shim_dir="$(mktemp -d)"
cleanup() {
  rm -rf "${shim_dir}"
}
trap cleanup EXIT HUP INT TERM

cat > "${shim_dir}/cargo" <<'EOF'
#!/usr/bin/env sh
set -eu

if [ "${1:-}" = "metadata" ]; then
  for arg in "$@"; do
    if [ "${arg}" = "--locked" ]; then
      exec "${RHWP_WASM_PACK_REAL_CARGO}" "$@"
    fi
  done
  exec "${RHWP_WASM_PACK_REAL_CARGO}" "$@" --locked
fi

# The measured CI path can parallelize rhwp without rebuilding dependencies
# with a different profile. Metadata and all other Cargo calls stay untouched.
units="${RHWP_WASM_CODEGEN_UNITS:-}"
if [ "${1:-}" = "build" ] && { [ "${RHWP_WASM_CDYLIB_ONLY:-0}" = "1" ] || [ -n "$units" ]; }; then
  shift
  release=0
  library=0
  wasm=0
  if [ "${CARGO_BUILD_TARGET:-}" = "wasm32-unknown-unknown" ]; then wasm=1; fi
  previous=""
  for arg in "$@"; do
    case "${arg}" in
      --release) release=1 ;;
      --lib) library=1 ;;
      --target=wasm32-unknown-unknown) wasm=1 ;;
      --target=*) wasm=0 ;;
      --profile|--profile=*|--config|--config=*|--package|--package=*|-p|-p?*|--workspace|--)
        echo "WASM build override requires the standard release invocation without profile/config overrides" >&2
        exit 2 ;;
    esac
    if [ "${previous}" = "--target" ]; then
      wasm=0
      if [ "${arg}" = "wasm32-unknown-unknown" ]; then wasm=1; fi
    fi
    previous="${arg}"
  done
  if [ "${release}${library}${wasm}" != "111" ]; then
    echo "WASM build override requires --release --lib --target wasm32-unknown-unknown" >&2
    exit 2
  fi
  if [ -n "$units" ]; then
    if [ "$units" != 16 ] || [ "${RHWP_WASM_CDYLIB_ONLY:-0}" != 0 ]; then
      echo "parallel codegen requires standard WASM with 16 units" >&2
      exit 2
    fi
    exec "${RHWP_WASM_PACK_REAL_CARGO}" build "$@" --config "profile.release.package.rhwp.codegen-units=$units"
  fi
  exec "${RHWP_WASM_PACK_REAL_CARGO}" rustc "$@" \
    --package rhwp --crate-type cdylib --config profile.release.lto=false
fi

exec "${RHWP_WASM_PACK_REAL_CARGO}" "$@"
EOF
chmod +x "${shim_dir}/cargo"

PATH="${shim_dir}:${PATH}" \
  RHWP_WASM_PACK_REAL_CARGO="${real_cargo}" \
  wasm-pack build "$@" --locked
