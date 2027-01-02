#!/bin/sh
# Firefox 심사용 소스는 제출할 커밋에서만 뽑는다. 빌드 산출물과 로컬 변경은 포함하지 않는다.
set -eu
if [ "$#" -ne 1 ]; then
  echo "usage: sh scripts/package-firefox-source.sh <output-directory>" >&2
  exit 2
fi

mkdir -p "$1"
out=$(cd "$1" && pwd -P)
cd "$(git rev-parse --show-toplevel)"
rev=$(git rev-parse HEAD)
version=$(git show "$rev:rhwp-firefox/manifest.json" | node -p "JSON.parse(require('fs').readFileSync(0, 'utf8')).version")
tmp=$(mktemp -d "$out/.amo-source.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
archive="rhwp-source-$version-amo.zip"

git archive --format=zip --prefix=rhwp-source/ --output="$tmp/$archive" "$rev" -- \
  Cargo.toml Cargo.lock build.rs rust-toolchain.toml rustfmt.toml \
  Dockerfile docker-compose.yml .env.docker.example LICENSE README.md README_EN.md \
  CHANGELOG.md CHANGELOG_EN.md THIRD_PARTY_LICENSES.md llms.txt src crates vendor \
  rhwp-studio rhwp-firefox rhwp-shared licenses assets/licenses assets/fonts assets/font-rules \
  data/font-metrics packaging/crates-io assets/logo/logo-32.png saved/blank2010.hwp \
  ttfs/opensource/NotoSansKR-Regular.ttf ttfs/opensource/NotoSansKR-OFL.txt scripts \
  npm/README.md npm/editor npm/hwpctrl-ocx bindings/Native tools/font-metric-gen \
  wasm-modules/rhwp-pdf-wasm tools/rhwp-subsecond tools/batch-convert \
  tools/llm_verifier/verdict_protocol tools/llm_verifier/claim_bind tools/llm_verifier/criteria_decomp \
  mydocs/manual/agent_knowledge_map.md mydocs/manual/agent_troubleshooting_guide.md \
  mydocs/manual/recipes mydocs/manual/gym_optional_tool.md mydocs/tech/agent_roadmap/atlas_r1_r200.md \
  mydocs/tech/agent_runtime/version_policy.md "mydocs/release/release_notes_v$version.md" \
  "mydocs/release/release_notes_v${version}_EN.md" \
  ':(exclude)rhwp-studio/public/samples' ':(exclude,glob)tools/llm_verifier/*/fixtures/**' ':(exclude)scripts/tests'

# default-members 밖의 멤버도 필요하다. 실제 ZIP에서 누락을 잡은 뒤에만 결과를 내놓는다.
unzip -q "$tmp/$archive" -d "$tmp"
(
  cd "$tmp/rhwp-source"
  if [ ! -L rhwp-studio/public/fonts ] || [ ! -d rhwp-studio/public/fonts ]; then
    echo "Studio 글꼴 링크를 확인하세요." >&2
    exit 1
  fi
  for file in rhwp-firefox/sw/*.js; do
    test -f "$file" || { echo "Firefox 공용 모듈이 없습니다. $file" >&2; exit 1; }
  done
  cargo metadata --locked --offline --no-deps --format-version 1 >/dev/null
)
mv "$tmp/$archive" "$out/$archive"
printf '%s  %s\n' "$rev" "$out/$archive"
