---
kind: guide
status: active
canonical: mydocs/manual/dev_environment_guide.md
last_verified: 2027-01-03
---

# 개발 환경 가이드

이 문서는 macOS, Linux, Windows에서 rhwp를 로컬 빌드·테스트하고 rhwp-studio를 실행하는 공통 절차를
설명한다. 개인 PC 이름, 사설 서버, 개인 경로는 프로젝트 계약이 아니다.

## 준비 도구

- Rust stable toolchain과 Cargo
- `wasm-pack`
- Node.js와 npm. Studio 단위 테스트에는 [CI의 `frontend-unit-gates`](../../.github/workflows/ci.yml)와
  같은 Node.js 주 버전을 사용한다. `npm test`의 자식 프로세스에서
  `bad option: --experimental-transform-types`가 나오면 `node -v`와 CI의 `node-version`을 대조한다.
- Python 3.12(PDF/SVG 기준 비교를 수행할 때)
- Git
- 선택 도구: `actionlint`, Poppler(`pdfinfo`, `pdftoppm`), `rsvg-convert`

설치 여부는 다음처럼 확인한다.

```bash
rustc --version
cargo --version
wasm-pack --version
node --version
npm --version
python3.12 --version
```

## Python 로컬 가상환경

PDF raster·픽셀 대조처럼 추가 Python 패키지가 필요한 저장소 도구는 시스템 Python에
직접 설치하지 않고 저장소 루트의 Python 3.12 `venv/`만 사용한다. macOS·Linux의 시스템
Python은 PEP 668에 따라 직접 설치를 거부할 수 있고, 전역 설치는 다른 작업의 의존성을
바꿀 수 있다. `venv/`는 `.gitignore`의 `/venv/` 규칙으로 Git 대상에서 제외한다.

저장소 루트에서 최초 1회 다음처럼 만든다.

```bash
python3.12 -m venv venv
venv/bin/python --version
```

POSIX 셸에서는 activate 여부와 무관하게 `venv/bin/python`을 명시해 실행한다. Windows에서는
`venv\\Scripts\\python.exe`를 사용한다. 설치 실패를 피하려고 시스템 Python에
`--break-system-packages`를 사용하거나 `venv/` 내용을 Git에 추가하지 않는다. 필요한 패키지와
실행 명령은 각 도구 문서가 정의하며, PDF/SVG 기준 비교는
[`tools/fidelity_compare/README.md`](../../tools/fidelity_compare/README.md)를 따른다.

## 저장소와 브랜치

로컬 검증 기준은 최신 `upstream/devel`이다. 일반 변경은 작업 브랜치에서 검증한 뒤 `devel` 대상 PR로
통합하며 `upstream/devel`에 직접 push하지 않는다.

fork를 clone하면 원격은 fork를 가리키는 `origin` 하나뿐이다. 원본 저장소를 가리키는 `upstream`을
최초 1회 등록한다.

```bash
git remote add upstream https://github.com/edwardkim/rhwp.git
git remote -v
```

이후 작업 브랜치는 최신 `upstream/devel`에서 만든다.

```bash
git fetch upstream
git switch -c <work-branch> upstream/devel
```

원격 이름이나 쓰기 가능한 원격은 clone 방식과 권한에 따라 다를 수 있다. PR 준비·merge의 역할별 절차는
[PR 리뷰·통합 워크플로우](pr_review_workflow.md)를 따른다.

## 빌드 병렬도

Native·fresh WASM·테스트 컴파일의 Cargo 빌드 잡 수는 모든 OS에서 **논리 CPU 수 − 2, 최소 1개**를
시작값으로 권장한다. 강제값은 아니며 메모리 여유, 다른 작업의 CPU 사용량, 실제 빌드 시간에 맞게
`CARGO_BUILD_JOBS`를 늘리거나 줄일 수 있다. 아래는 권장 시작값을 설정하는 예시이며, CPU 수가
1개 또는 2개이면 잡 수를 1개로 계산한다.

Linux:

```bash
rhwp_build_cpu_count="$(nproc)"
rhwp_build_jobs=$((rhwp_build_cpu_count > 2 ? rhwp_build_cpu_count - 2 : 1))
export CARGO_BUILD_JOBS="$rhwp_build_jobs"
```

macOS:

```bash
rhwp_build_cpu_count="$(sysctl -n hw.logicalcpu)"
rhwp_build_jobs=$((rhwp_build_cpu_count > 2 ? rhwp_build_cpu_count - 2 : 1))
export CARGO_BUILD_JOBS="$rhwp_build_jobs"
```

Windows PowerShell:

```powershell
$rhwpBuildJobs = [Math]::Max(1, [Environment]::ProcessorCount - 2)
$env:CARGO_BUILD_JOBS = [string]$rhwpBuildJobs
```

Windows 대화형 cmd에서는 PowerShell로 수량을 계산한다. `.cmd` 파일에서는 `%J`를 `%%J`로 바꾼다.

```bat
for /f %J in ('powershell.exe -NoProfile -Command "[Math]::Max(1, [Environment]::ProcessorCount - 2)"') do set "CARGO_BUILD_JOBS=%J"
```

`--jobs`/`-j`를 명시하면 환경변수보다 우선한다. 환경에 맞춰 조절한 수량을 전달할 수 있다.
빌드 잡 수는 Cargo의 동시 작업 수이고, `codegen-units`는 crate 내부 코드 생성 분할 수다.
테스트 실행의 `--test-threads`와도 별개이며, CPU 두 개가 항상 유휴 상태라는 뜻은 아니다.
공용 `target/pr-review`를 사용하는 Cargo 명령은 잡 수와 무관하게 순차 실행한다.

fresh WASM의 `codegen-units=16`도 권장 시작값이며, 빌드 시간·메모리·출력 크기·실행 성능을 보고
조절할 수 있다. WASM용 설정은 해당 명령에만 적용해 Native 프로필에 영향을 주지 않도록 한다.
POSIX 셸에서는 다음처럼 명령 범위를 한정할 수 있다.

```bash
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  scripts/wasm-pack-locked.sh --target web --out-dir pkg
```

Windows PowerShell에서는 같은 명령을 실행하는 동안만 `$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'`을
설정하고, 종료 후 이전 환경변수 값으로 복원한다. cmd도 WASM 명령 동안만 같은 환경변수를 설정한다.
설정 변경으로 재컴파일될 수 있으며, 이전 설정으로 시작한 빌드는 새 설정으로 실행한 결과와 구분한다.

### Studio production 확인 환경 (#11365)

[Studio 기능 검사와 CDP 연결](e2e-cdp.md)은 개발 서버(기본 **7700**)에서 진행한다.
Lighthouse 측정과 서비스 워커·사전 캐시·지연 로드 확인에는 배포 빌드(**7701**)를 사용한다.
두 환경은 번들링 방식이 다르다. 2027-01-02 Desktop Lighthouse 측정에서 개발 서버는
59점, 배포 빌드는 95점이었다.

WSL2에서 Lighthouse를 실행하면 Windows의 임시 경로가 역슬래시를 포함한 폴더 이름으로
작업 트리에 남을 수 있다. 저장소 루트에서 아래 명령으로 일반 경로와 Windows 경로가
모두 [Git 제외 규칙](../../.gitignore)에 해당하는지 확인한다. 예시 폴더를 만들 필요는 없다.

```bash
git check-ignore -v -- 'lighthouse.example/Default/Preferences' 'C:\Temp\lighthouse.example/Default/Preferences'
```

두 경로 모두 출력되는지 확인한다. 이미 스테이징한 파일에는 제외 규칙이 소급 적용되지 않으므로
`git diff --cached --name-only`도 확인한다.

배포 빌드를 갱신하고 확인 서버를 시작하려면 저장소 루트에서 다음 명령을 실행한다.

```bash
CARGO_TARGET_DIR="${rhwp_review_target_dir:?}" python3 scripts/studio_prod_refresh.py --serve
```

- Linux·Windows(PowerShell)·macOS 공통이다. wasm 빌드는 내부에서 OS 에 맞는
  `scripts/wasm-pack-locked.sh`/`.ps1` 을 Studio 분리 구성(#11307)으로 호출하고
  `pkg-pdf` 도 함께 만든다. `--force-wasm`/`--skip-wasm` 으로 감지를 우회할 수 있다.
- 마지막 wasm 빌드의 source SHA 는 ignored `output/studio-prod-refresh/` 에
  기록되어, TS·CSS·문서만 바뀐 경우 13분+ 의 wasm 재빌드를 건너뛴다.
- 이 앱은 PWA 라 7701 의 service worker 가 자산을 캐시한다 — 새 빌드 직후
  확인은 하드 리로드(Ctrl+Shift+R)를 권장한다(번들은 해시 파일명이라 일반
  리로드로도 곧 갱신된다).
- 상시 기동은 선택 사항이다. 원하는 환경에서만 자기 OS 방식으로 등록한다:
  WSL/Linux 는 systemd user 서비스(+`loginctl enable-linger`), macOS 는
  launchd, Windows 는 시작 프로그램/작업 스케줄러에
  `python3 scripts/studio_prod_refresh.py --skip-wasm --serve` 를 건다.

### Studio 분리 WASM 구성 (#11307)

Studio(Pages)용 본편 번들은 PDF 파서 표면을 뺀 구성으로 빌드하고, PDF 가져오기는
분리 모듈 `pkg-pdf/`를 Worker 가 lazy 로드한다. npm 배포(`npm-publish.yml`)는
기존 default(full) 구성을 유지하므로 npm 소비자 표면은 바뀌지 않는다.

```bash
# 본편(pkg/): PDF 파서 표면 제외 — 전송 약 -23%
CARGO_TARGET_DIR="${rhwp_review_target_dir:?}"   scripts/wasm-pack-locked.sh --target web --out-dir pkg   --no-default-features   --features "console_error_panic_hook,wasm-api,native-webfont-download,pdf-import,pdf-jbig2,pdf-jpeg2000,pdf-icc"

# 분리 PDF 변환 모듈(pkg-pdf/)
CARGO_TARGET_DIR="${rhwp_review_target_dir:?}"   scripts/wasm-pack-locked.sh wasm-modules/rhwp-pdf-wasm --target web --release --out-dir ../../pkg-pdf
```

- 같은 공용 target 에서 default(full)와 분리 구성을 번갈아 빌드하면 cargo 가
  공유 출력 경로(`release/rhwp.wasm`)의 이전 구성 산출물을 fingerprint-fresh 로
  재사용할 수 있다. 구성 전환 직후에는 `touch src/lib.rs` 로 재링크를 강제하거나
  산출 `pkg/rhwp.js` 에서 `PdfImportRequest` 부재(분리 구성) 여부를 확인한다.
- npm 검증과 [브라우저 확장 빌드](chrome_edge_extension_build_deploy.md#확장용-wasm-준비)는
  기본 기능을 포함한 합본을 사용한다. 분리 구성에서 돌아올 때는 저장소 루트에서
  `sh scripts/wasm-pack-locked.sh --target web --release`를 실행한다. 확장 빌드는
  `pkg/`의 PDF 가져오기 API를 실행하고 분리형 본체가 남아 있으면 중단한다.
- `public/` 제공 경로는 `scripts/sync_studio_wasm.py` 가 `pkg-pdf/` 존재 시 함께
  동기화한다.

## 디스크 공간이 부족할 때

빌드 캐시를 정리하기 전에 **종료된 검증용 Chromium/Puppeteer 임시 프로필**의 용량을
확인하고 삭제하는 것을 권장한다. PNG 방식의 fresh WASM 검증도 Chromium을 사용하며,
중단된 실행이 임시 프로필과 캐시를 남길 수 있다. 공유 `target/pr-review`를 임의로
삭제·초기화하지 않는다. 검증·후속 처리 종료 후의 `target/pr-review/debug` 전체 삭제는
[종료 정리 절차](pr_review/post_merge.md#771-검토-전용-target)에 따른 명시적 정리 대상이다.
해당 빌드·테스트의 사용 종료를 확인하고 다른 target profile은 재사용한다.

Linux Snap Chromium의 후보 경로는 `/tmp/snap-private-tmp/snap.chromium/tmp/`다.
일반 Chromium/Puppeteer와 다른 OS에서는 실제 실행의 임시 경로·`--user-data-dir`를 먼저
확인한다. 설치 경로나 일반 사용자의 브라우저 프로필을 임시 프로필로 추정하지 않는다.

1. 임시 루트의 용량·항목별 수정 시각·소유자를 확인한다. 기본 후보는 24시간 이상 지난
   항목이며 환경과 작업에 맞게 보존 기간을 조절할 수 있다. 하위 파일의 최근 변경도 확인한다.
2. 실행 중인 프로세스의 프로필 경로·작업 디렉터리·열린 파일 참조와 `SingletonLock` 등의
   잠금 PID를 대조한다. 오래된 시각이나 잠금 파일 존재·부재만으로 종료를 단정하지 않는다.
   사용 중이거나 판정이 불확실한 항목은 보존한다.
3. 삭제할 정확한 경로와 사용 중 아님을 확인한 근거를 ignored 검증 로그에 기록한다.
   삭제 직전에도 경로·소유자·사용 여부를 재확인하고 해당 임시 항목만 제거한다.
   임시 루트 전체, `.snap`·`.X11-unix` 같은 시스템 항목, 현재 프로필, 일반 사용자 프로필,
   쿠키·방문 기록이 있는 일반 사용자 데이터와 검증 증적은 일괄 삭제하지 않는다.
4. 삭제 결과·실패 항목·전후 파일시스템 여유 공간을 기록한다. 예상 삭제 용량과 다른 작업의
   쓰기·정리가 함께 반영된 실제 여유 공간 증가는 구분한다.

`target/pr-review`의 **종료된 오래된 증분 캐시**도 공간 확보를 위한 정리 후보로 권장한다.
공유 target을 사용하는 Cargo·rustc·wasm-pack·wasm-opt 작업이 모두 종료된 뒤, 캐시별
용량·수정 시각·작업 소유와 사용 여부를 확인한다. Native 또는 WASM 프로필 아래
`incremental`에 있는 사용하지 않는 정확한 캐시 하위 경로만 지정해 삭제하고, 삭제 목록과
전후 여유 공간을 기록한다. 경과 시간만으로 사용하지 않는다고 단정하거나 `incremental`
전체를 일괄 삭제하지 않는다. target 전체·프로필 디렉터리·실행 파일·`deps`·`.fingerprint`·
다른 작업의 산출물은 보존한다. 삭제한 증분 캐시는 이후 빌드에서 재생성될 수 있다.
위 증분 캐시 선별 정리와 달리 검토 종료 시의 `target/pr-review/debug`는 디렉터리 전체를 정리한다.

## 네이티브 빌드와 테스트

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
cargo build --locked -p rhwp-cli --bins
cargo test --locked --lib
cargo build --locked --release -p rhwp-cli --bins
cargo fmt --all -- --check
```

PR 전 전체 회귀 범위는 변경 위험도와 [PR 리뷰·통합 워크플로우](pr_review_workflow.md)에 따라 결정한다.
macOS에서 통합 테스트 바이너리별 release LTO 링크가 오래 걸릴 때는 다음 프로필을 사용한다.

```bash
cargo test --release --lib
node scripts/with-test-cli.mjs cargo nextest run \
  --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
```

새 Rust integration test는 `tests/cases/`에 원본 `.rs` 파일만 추가하고 suite를 직접 선택하지 않는다.
기여 PR에는 원본만 제출한다. 아래 명령은 일반 기여자의 PR checkout이 아니라 별도의 PR review
worktree와 CI에서만 실행한다. 이 단계가 source 크기와 test 수를 기준으로 기존 generated suite에
자동 배정한다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-rust-test.mjs <확장자를_뺀_test_source_이름>
```

`tests/suites/suite-policy.json`과 `tests/suites/unit-test-tier-policy.json`은 추적 정책이고, `tests/generated/`, `tests/suites/manifest.json`은 파생 산출물이며
직접 수정하거나 PR에 포함하지 않는다. 일반 기여자는 `--prepare`를 실행해 파생 결과를 자신의 PR에
등록하지 않으며, PR 전에는 `node --test scripts/tests/rust-test-suite-manifest.test.mjs`로 배정 규칙만
확인한다. review worktree의 기본 `--prepare`는 이름 변경·삭제와 신규 source를 harness에만 반영하며
root `Cargo.toml`은 바꾸지 않는다. 통합 불가 예외 target registry가 달라진 경우에만 메인터너 전용 PR에서
`--sync-cargo-targets`로 Cargo marker 블록을 동기화한다. 검증 뒤 worktree에 남은 파생 변경은 복원한다. 전체 배정 정책과 PR 검증 절차는
[로컬 사전 검증](pr_review/local_validation.md)의 "integration test source 추가와 자동 sharding"을 따른다.

제품 소스의 기존 `#[cfg(test)]`는 의존성에 따라 `integration_ready`, `test_support`, `white_box`로
차등 관리한다. root `src/`와 내부 `crates/*/src/`를 모두 검사한다. 신규 소스 테스트 모듈과 test
support 항목은 추가하지 않고 공개 API 회귀는 `tests/cases/`로 보낸다. source-side `#[cfg(test)]`를
변경한 기여자는 다음 계약 검사를 실행할 수 있다. 이 검사는 manifest 준비와 별개로 source·정책만 읽는다.
기존 기준선의 증가는 차단하지만 테스트를 외부로 이동하거나 production crate와 함께 분리하는 변경은 허용한다.

```bash
node --test scripts/tests/rust-unit-test-tiers.test.mjs
node scripts/rust-unit-test-tiers.mjs --check
```

`--check`는 source와 정책을 메모리에서 비교할 뿐 파일을 생성·수정하지 않는다. 진단용 inventory가 필요할 때만 `--generate`를 실행하며 결과는 `tests/generated/unit-test-tiers.json`에 남고 PR에 포함하지 않는다.
PR CI에서는 같은 검사에 `--base-ref`를 전달해 base 브랜치 source와 정책을 별도로 대조한다.
따라서 새 최상위 `tests/*.rs`나 `--accept-baseline`을 이용한 source-side 테스트 증가는
생성물을 함께 커밋해도 실패한다. Git rename으로 확인되고 테스트 수가 늘지 않는 내부 crate
이동은 허용한다.

[rhwp-cli](../../crates/rhwp-cli/README.md)가 세 실행 파일을 제공한다. 개발 도구는
`cargo build --locked -p font-metric-gen --features dev-tools`로 별도 빌드한다.
CLI가 필요한 통합 검사는 `node scripts/run-rust-test.mjs <case>`로 실행한다.
워크스페이스의 `default-members`에는 루트와 `crates/*`가 포함된다. 위의 전체 nextest 명령은 내부 크레이트 검사도 실행한다. 새 내부 crate는 `crates/` 아래에
추가해 이 계약에서 빠지지 않게 한다.

`release-test`는 통합 테스트 시간을 줄이기 위한 프로필이며 실제 release 산출물은 계속
`cargo build --release`로 만든다.
nextest 기본 동시성은 현재 host를 따른다. CPU·메모리·동시 작업을 확인해 조정할 때만
`--test-threads <현재 환경에 맞는 값>`을 추가하며, 문서의 과거 측정값을 고정값으로 복사하지 않는다.
선택 절차와 OS별 CPU 확인 명령은 [로컬 사전 검증](pr_review/local_validation.md#고정-review-target과-실행-환경)을 따른다.

## WASM 빌드

Rust 또는 WASM 경계가 바뀌면 저장소 루트에서 `pkg/`를 갱신한다.

일반 로컬 빌드와 Vite 개발 서버는 `pkg/`를 사용한다. 배포 검증이나 `rhwp-studio/public/`을 직접
제공하는 호스트에서는 사용할 web WASM을 빌드한 뒤 저장소 루트에서 아래 명령을 실행한다.
이 명령은 JS·WASM·타입 선언 두 개를 같은 `pkg/`에서 복사한다.

```bash
python3 scripts/sync_studio_wasm.py
```

Windows에서는 `py -3 scripts/sync_studio_wasm.py`로 같은 작업을 수행한다.

**Docker는 필수 설치 조건이 아니다.** Windows·macOS·Linux 모두 환경에 따라 Docker 또는
호스트의 최적화 포함 빌드를 선택할 수 있다. PR 제출 전에는 [로컬 사전 검증의 환경별 경로](pr_review/local_validation.md#환경에-따른-fresh-wasm-검증)와
변경 범위별 필수 검증을 완료한다. Docker 미설치·daemon 접근 불가를 WASM 검증 생략 사유로 삼지 않는다.

### Docker 실행 가능 환경

`docker compose version`과 `docker info`가 성공하고, 공용 target의 마운트·읽기/쓰기·Cargo
hard-link를 지원하면 Docker 경로를 사용할 수 있다. 최초 한 번만 `.env.docker`가 없을 때 예제를
복사하고 기존 파일은 덮어쓰지 않는다. Linux 등 POSIX 셸에서 공용 target을 다음처럼 연결한다.

```bash
if [ ! -f .env.docker ]; then cp .env.docker.example .env.docker; fi
mkdir -p "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
docker compose --env-file .env.docker run --rm \
  --user "$(id -u):$(id -g)" \
  --env HOST_UID="$(id -u)" --env HOST_GID="$(id -g)" \
  --env CARGO_TARGET_DIR=/review-target \
  --volume "${rhwp_review_target_dir}:/review-target" wasm
```

`/review-target`는 호스트의 기존 `target/pr-review`와 같은 물리적 캐시다. Compose 기본값의
`/build-target` named volume은 별도 캐시이므로 로컬 PR 검증에서는 위 환경 변수·마운트를 지정한다.
Windows Docker Desktop 등의 bind mount가 hard-link나 공용 target 접근을 지원하지 않으면
아래 호스트 빌드를 사용한다. 별도 캐시를 만들거나 공용 target을 강제로 변경하지 않는다. 빌드 시작 시에는 이전에 중단된 wasm-pack이 남긴 `pkg/*-opt.wasm`만 제거한다.
이 파일을 남기면 wasm-pack이 임시 최적화 결과를 다시 입력으로 열거해 무한 실행 또는
`*-opt.wasm-opt.wasm` 실패로 이어질 수 있다. (#4089)

서로 다른 worktree에서 같은 공용 target을 사용할 때는 source의
수정 시각이 캐시보다 오래되어 이전 worktree의 산출물이 재사용될 수 있다. 짧은 빌드 성공이나
산출물 간 동일 해시만으로 source 일치를 판정하지 않는다. 기준 source SHA와 실제 JS/API의
추가·제거 내용을 대조하고, 불일치 산출물은 증거에서 제외한 뒤 변경 패키지의 재컴파일을 확인한다.
공유 cache 전체를 삭제해 해결하지 않는다.

### PDF 이미지 코덱 선택

기본 PDF 빌드의 JBIG2·JPEG 2000은 비활성입니다. 필요한 것만 `--features pdf-jbig2` 또는
`--features pdf-jpeg2000`으로 추가합니다. 두 코덱은 `--features pdf-jbig2,pdf-jpeg2000`입니다.
Native Cargo와 `scripts/wasm-pack-locked.sh` 모두 이 feature 인자를 받습니다.
`native-skia`·`wasm-api` 선택과 코덱 선택을 구분합니다. 실제 명령, 산출물 지원 확인과
실패 대응은 [PDF 이미지 코덱 가이드](pdf_image_codecs.md)를 따릅니다.

### Studio에서 PDF 직접 열기

기본 Native·WASM 빌드는 `pdf-import`를 포함한다. Docker와 호스트 빌드 모두 기본 feature로
Studio의 PDF 열기를 사용할 수 있다. 추가 feature 지정은 필요하지 않다. 아래는 Docker 사용 가능
환경의 예시이며 `.env.docker`는 위 준비 절차를 재사용한다. Docker 사용 불가 환경에서는 아래
호스트 빌드를 완료하고 `pkg/`의 JS·WASM으로 실제 PDF 열기를 확인한다.

```bash
docker compose --env-file .env.docker run --rm --no-deps \
  --user "$(id -u):$(id -g)" \
  --env HOST_UID="$(id -u)" --env HOST_GID="$(id -g)" \
  --env CARGO_TARGET_DIR=/review-target \
  --volume "${rhwp_review_target_dir:?공용 target 경로를 먼저 고정하세요}:/review-target" wasm sh -ec '
  finish() {
    status=$?
    chown -R "$HOST_UID:$HOST_GID" pkg
    exit "$status"
  }
  trap finish EXIT
  rm -f pkg/*-opt.wasm
  scripts/wasm-pack-locked.sh --target web --out-dir pkg
'
```

이후 `pkg/`의 JS·WASM SHA-256과 Studio가 실제로 제공하는 바이트를 확인한다. 개발 서버를
시작하거나 새로고침한 뒤 파일 → 열기(Ctrl/Cmd+O) 또는 문서 영역 드롭으로 PDF를 직접 열 수 있다.
지원 여부는 실제 WASM의 `HwpDocument.supportsPdfImport()` 결과로 결정한다. 이전 bundle이나
`pdf-import`를 제외하고 `wasm-api`를 유지한 빌드에서는 PDF를 열기 목록에 추가하지 않으며
HWP/HWPX/HML 열기는 유지한다. Studio용 명시적 제외 빌드는
`--no-default-features --features console_error_panic_hook,wasm-api`를 사용한다.
`--no-default-features`만 지정하면 라이브러리 소비용으로 JS facade와 자동 start도 제외되므로
Studio 패키지의 PDF 제외 옵션으로 단독 사용하지 않는다.

PDF 원본은 입력으로 보존한다. 첫 저장은 HWP/HWPX 출력 형식을 선택하며, 원본 핸들에
내용을 덮어쓰지 않는다. 현재 Studio 가져오기는 동기 WASM 호출이므로 진행 표시가 취소나
시간 제한을 보장하지 않는다. PDF의 줄/문단 복원·지원 제한과 parser allocation 감사는
별도 범위이며, 자세한 API/Worker 계약은 [공용 PDF 모듈](../../rhwp-shared/pdf/README.md)을 따른다.

### Docker 실행 불가 환경의 호스트 빌드

Docker가 없거나 사용할 수 없으면 호스트의 Rust·`wasm32-unknown-unknown` target·`wasm-pack`을
준비하고 저장소 루트에서 아래 명령을 실행한다. **최적화를 포함해 성공한 호스트 빌드는 정식
로컬 검증 경로다.** Docker를 추가 설치·복구하거나 동일 빌드를 컨테이너에서 반복할 의무는 없다.
모든 OS에서 [고정 review target 준비](pr_review/local_validation.md#고정-review-target과-실행-환경)를
기본 작업공간에서 먼저 수행한다. worktree에서도 같은 공용 절대 target을 사용한다.

Linux/macOS에서는 다음 locked wrapper를 사용한다. `cargo metadata`와 `cargo build` 모두에
`--locked`를 적용하므로 루트 `Cargo.lock`을 임의 갱신하지 않는다.

```bash
CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  scripts/wasm-pack-locked.sh --target web --out-dir pkg
```

Windows PowerShell에서는 아래 locked wrapper를 사용한다. 종료 코드 확인과 이전 환경 변수 복원을 포함한 전체 명령은
[Windows 호스트 실행 예시](pr_review/local_validation.md#환경에-따른-fresh-wasm-검증)를 따른다.

```powershell
# CARGO_TARGET_DIR을 공용 $rhwpReviewTargetDir로 지정한 같은 셸에서 실행한다.
.\scripts\wasm-pack-locked.ps1 --target web --out-dir pkg
```

Windows `cmd.exe`에서는 같은 공용 target을 `CARGO_TARGET_DIR`에 지정하고
`scripts\wasm-pack-locked.cmd --target web --out-dir pkg`를 사용한다. 셸별 환경 변수 문법을
구분하고 성공 후 Studio가 읽는 `pkg/`의 JS·WASM·타입 선언을 확인한다.

어느 경로든 source SHA·도구 버전·옵션·최적화 종료 결과·산출물 해시를 기록한다. 이어 동일 fresh
package로 브라우저 동작과 필요한 Visual Sweep을 완료한다. 실제 응답과 해당 빌드의 `pkg/`를 대조한다.

### 최적화 실패의 진단

`--no-opt`는 최적화 단계의 문제를 분리하는 진단 옵션이다. Docker 사용 불가 환경의 유일한
대체 경로나 제출용 빌드로 취급하지 않는다. 진단 뒤에는 Docker 또는 호스트 경로 중 하나에서
최적화를 포함한 빌드와 필수 검증을 완료한다.

```bash
# 진단 전용: 최종 fresh WASM 검증 완료로 기록하지 않는다.
CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt
```

WASM release의 산출물 선택을 비교하는 선택 경로는 다음과 같습니다. 기본 동작은 바뀌지 않습니다.

```bash
RHWP_WASM_CDYLIB_ONLY=1 CARGO_TARGET_DIR=target/pr-review \
  scripts/wasm-pack-locked.sh --target web --out-dir pkg --release
```

이 POSIX wrapper 옵션은 `rhwp`의 WASM `cdylib`만 생성합니다. Rust/Cargo 1.93.1에서 기존
`rlib+cdylib` 빌드는 `lto=true`여도 cross-crate LTO를 실행하지 않으므로, 이 경로는 명령 범위의
`profile.release.lto=false`로 그 실효 조건을 유지합니다. manifest의 release 설정 문구를 그대로
적용하는 경로와는 구분합니다. wasm-pack의 wasm-bindgen·wasm-opt·패키징을 유지하며,
Native/Rust 소비자를 위한 rlib 설정은 바꾸지 않습니다. 별도 profile/config/package 인자를 함께
넘기지 않습니다. CI에서 채택할 때는 기존 release 캐시와 산출물 선택·프로필 키를 구분해야 합니다.
PowerShell wrapper의 옵션은 아닙니다. 근거와 검증 범위는
[빌드 비용 조사](https://github.com/edwardkim/rhwp/blob/7aa36953478812711e671d55c16b5daa11cd7a7a/mydocs/report/task_m100_7473_rust_phases.md)를 참고합니다.

반복·무한 최적화가 발생하면 실행 중인 wasm-pack·wasm-opt와 `pkg/*-opt.wasm` 잔재를 먼저 확인한다.
실행 중인 파일을 지우거나 공유 cache 전체를 초기화하지 않는다. 종료된 실행의 정확한 임시 잔재와
도구 환경을 보정한 뒤 최적화 포함 빌드를 다시 완료한다. Windows도 같은 원칙을 따른다.

TypeScript와 CSS는 Vite가 다시 읽지만 Rust 변경은 위 빌드가 끝나야 브라우저에 반영된다.

### 개발·시각 CI·배포의 빌드 경로 (#7473)

| 목적 | WASM 경로 | 책임 |
| --- | --- | --- |
| 로컬 반복 확인 | 기존 locked wrapper의 `--no-opt` 또는 `--dev` | 빠른 진단. 배포 최적화 검증과 구분 |
| Frontend package gate | `wasm-pack build --target web --dev` | 타입·unit·package 계약 |
| PR Render Diff | `python3 scripts/measure_render_diff_wasm.py --profile release --build-mode standard` | 배포와 같은 release 설정·wasm-opt 산출물로 Canvas/PDF 및 readiness 검사 |
| Full Renderer Sweep | 기존 `wasm-pack build --target web --release` | 수동 전체 sweep |
| npm / Pages | PR과 같은 measurement helper의 release+standard | 한 번 빌드한 WASM으로 Canvas·direct PDF 검사 후 같은 파일을 패키징 |

Render Diff는 `output/render-diff-build/build.json`에 source SHA·프로필·도구 명령/버전/해시·
산출물 해시·Cargo cache 정보를 저장한다. `build.log`와 `summary.md`의 구간 시간은 로그 수신
경계의 wall 근사이며 다운로드·설치·마무리 비용을 포함한다. 프로세스 자체 시간과 혼동하지 않는다.
최적화 실행이 관측되지 않은 release 빌드와 실패한 빌드는 성공 manifest로 인정하지 않는다.

`RHWP_WASM_BUILD_MANIFEST`가 설정된 E2E는 앱 초기화 중 Chrome이 실제 받은
`rhwp_bg.wasm` 응답의 SHA-256을 대조하고 `consumption/`에 증거를 남긴다.
manifest가 없는 일반 로컬 E2E는 기존 동작을 유지한다. 단순히 같은 URL을 다시 fetch한 결과를
사용하지 않는다. 큰 dev WASM을 관측할 수 있도록 CDP 응답 버퍼를 산출물 크기에 맞춘다.

비용 비교는 수동 Render Diff의 `wasm-profile=dev|release`와
`wasm-build-mode=auto|standard|cdylib`로 **동일 ref SHA**에서 실행한다.
`auto`는 프로필과 무관하게 기존 standard 경로를 선택한다. cdylib는 수동 비교에서 명시적으로
선택할 때만 사용하며 dev+cdylib는 거부한다. PR 실행은 release+standard이다.
cdylib 경로는 #7488의 명령 단위 `profile.release.lto=false`를 사용하므로 배포 설정과 구분한다.
manifest에는 실제 선택한 crate type·LTO 정책, wrapper/manifest hash와 runner CPU·이미지를 함께 남긴다.
Cargo cache의 exact key와 fallback prefix 모두 profile·crate type·LTO 정책별로 분리하며,
저장은 기존처럼 신뢰하는 main/devel 수동 실행에서만 허용한다. 이전 무구분 cache는 복원하지 않는다.
같은 runner 이미지·
Rust/도구·Chromium·fixture·폰트·캐시 상태를 확인하고 각 조건의 반복 수와 범위를 공개한다.
cache-hit=false는 부분 복원일 수도 있으므로 matched key/restore 로그를 함께 읽는다.
전체 job과 시각 검사 시간은 Actions attempt별 jobs API에서 얻고, 기존 다른 소스의 실행이나
로컬 시간으로 release 전환의 CI 증가분을 대신하지 않는다. 실행은 원격 CI 승인 후 진행한다.

배포 작업의 `verify-release-wasm` action은 이미 만든 패키지만 검사한다. source SHA·standard 설정·
wasm-opt 실행·JS/WASM 해시를 확인하고, Canvas/direct PDF를 통과한 브라우저의 실제 WASM 응답을
대조한 뒤 업로드한다. 검사 중 Native PDF 비교용 CLI는 별도로 빌드하지만 WASM은 다시 빌드하지 않는다.
Pages는 Vite가 만든 `dist/`의 JS/WASM 해시도 업로드 직전에 대조한다. 배포 경로에서는 설치 실패나
검사 실패를 skip으로 처리하지 않는다. 전체 문서·전체 쪽 검증을 뜻하지 않으며 기존 대표 3문서 각 1쪽의
검사 범위·허용치는 유지한다. 일반 PR의 실행 범위는 기존 trusted impact classifier를 유지한다.


## 웹한글컨트롤 호환 층

`@rhwp/hwpctrl` 개발은 일반 WASM 빌드 외에 패키지 공개 경로 검사와 OS별 시나리오 gate를 쓴다.
macOS·Linux도 WASM 자체 시나리오 검증을 실행할 수 있으며, Hancom 2022 COM Oracle의 새 수집은
Windows 전용이다. 소비자 연결 방법, 지원 범위, fixture 대조와 live Oracle의 검증 경계는
[웹한글컨트롤 호환 개발 가이드](webhwpctrl_compat_development.md)를 따른다.

## rhwp-studio

```bash
cd rhwp-studio
npm ci
npx vite --host 0.0.0.0 --port 7700
```

해당 포트가 이미 사용 중이면 기존 서버를 확인하거나 다른 포트를 지정한다. 브라우저 검증 절차는
[시각 검증 문서 지도](verification/README.md)와 각 E2E 가이드를 따른다.

### hwpctrl 없이 빌드하기 (studio 단독 배포)

studio 는 `dist/` 하나로 배포된다(`.github/workflows/deploy-pages.yml` 이 그것만 올린다). 기본
빌드에는 hwpctrl 플러그인이 **별도 청크**(약 54 kB)로 들어가고, 올리지 않으면 로드되지 않는다.

산출물에서 아예 빼려면:

```bash
cd rhwp-studio
npm run build:no-hwpctrl      # RHWP_WITHOUT_HWPCTRL=1
npm run dev:no-hwpctrl        # 개발 서버도 같은 구성으로
```

이 플래그는 `main.ts` 의 동적 import 를 상수 분기(`__RHWP_HWPCTRL__`) 안에 두어 **빌드 시점에
통째로 tree-shake** 한다. 그래서 `studio-plugin` 청크가 사라질 뿐 아니라 `npm/hwpctrl-ocx`
디렉터리 자체가 없어도 빌드가 성공한다(실측 확인). 그 구성에서 `plugins.load('hwpctrl')` 은
`PLUGIN_NOT_ALLOWED` 로 거절되고, 자동화·편집·다른 플러그인은 그대로 동작한다.

`pkg/`(Rust → WASM) 는 두 구성 모두에서 필요하다 — studio 의 엔진이다.

## Subsecond 핫패치 (개발 전용, Linux·macOS·WSL 전용)

Rust 를 고쳐도 WASM 재빌드 없이 실행 중인 브라우저에 반영하는 개발 전용 경로다. 기본 빌드에는
들어가지 않는다 — 루트 `Cargo.toml` 의 `subsecond-dev` feature 뒤에 있고, 그 feature 로 빌드해야
`applySubsecondDevtoolsMessage` 같은 export 가 생긴다.

**feature 를 켜는 것과 디버그 프로파일로 빌드하는 것은 별개의 두 조건이고, 둘 다 필요하다.**
`subsecond::HotFn::try_call`(`subsecond-0.7.10/src/lib.rs:411-414`)이 `if !cfg!(debug_assertions)`
로 점프 테이블을 아예 보지 않고 원본 함수를 부른다. 그래서 릴리스 프로파일로 빌드하면 경계를
아무리 잘 배치해도 모든 호출이 패치 이전 코드로 간다. `npm run subsecond:serve` 가 쓰는
`dx serve --web` 은 디버그가 기본이라 지금은 맞게 동작하지만 **그 의존은 우연이다** — `--release`
를 얹은 dx 나 직접 만든 릴리스 wasm 에서는 모든 층이 성공을 보고하는데 화면만 안 바뀐다. (#4596)

### 사전 조건과 최초 설치

- Linux, macOS 또는 WSL에서만 사용한다. Windows 네이티브에서는 `build.rs`가 필요한 심링크를 만들지 않아
  hot-patch를 지원하지 않는다.
- Rust/Cargo, Node.js/npm이 PATH에 있어야 한다. 프로젝트가 고정한 Dioxus CLI는 전역 설치하지 않고
  `target/dioxus-cli`에 설치한다.
- `wasm32-unknown-unknown` Rust target, Studio 의존성, Dioxus CLI를 다음 순서로 준비한다. 이미 설치된
  항목도 재실행해도 안전하다.

```bash
cd ~/rhwp
rustup target add wasm32-unknown-unknown

cd rhwp-studio
npm ci
npm run subsecond:install
```

`subsecond:install`은 루트 `Cargo.toml` 의 `subsecond` 정확 핀에서 버전을 유도해(#4580,
`scripts/dioxus-cli-version.mjs`) 그 버전의 `dioxus-cli`를 `../target/dioxus-cli/bin/dx`에 설치한다. 첫
`subsecond:serve`는 Dioxus가 맞는 `wasm-bindgen-cli`와 `esbuild`도 자동 설치하고 개발용 WASM을
처음 빌드하므로 수 분이 걸릴 수 있다. `target/dioxus-cli/`, `target/dx/`,
`target/rhwp-subsecond-vite/`는 로컬 생성물이며 커밋하지 않는다.

`subsecond:serve`는 Dioxus 대화형 제어를 켠다. 기동 배너의 `r`(전체 rebuild), `p`(자동 rebuild
토글), `v`(상세 로그), `/`(전체 단축키)은 실행 중인 터미널에서 사용할 수 있다. 대화형 제어를
끄면 배너는 단축키를 계속 보여도 키 입력은 동작하지 않으므로 `--interactive false`를 쓰지 않는다.

이 경로에서는 일반 배포용 `wasm-pack build --target web --out-dir pkg`를 먼저 실행할 필요가 없다.
`subsecond:serve`가 개발용 WASM을 `target/dx/`에 만들고, `dev:subsecond`가 필요한 JS/WASM 두 파일을
`target/rhwp-subsecond-vite/`로 동기화한다.

### feature 를 켠 채로 도는 검증 명령

평소 CI 는 `subsecond-dev` 를 켜지 않는다. 핫패치 경계나 어댑터를 고쳤으면 다음 둘을 직접 돌린다.

```bash
cargo clippy -p rhwp --all-targets --features subsecond-dev -- -D warnings
cargo check -p rhwp --lib --features subsecond-dev --target wasm32-unknown-unknown
```

브라우저용 엔진은 `-p rhwp --lib`로 지정한다. `rhwp-cli`는 기본 멤버에 포함되고
파일 시스템과 네이티브 전용 메서드를 사용하므로 WASM 빌드에서 제외한다. (#4588)

### 기동과 접속

두 터미널을 유지한다. `subsecond:serve`를 먼저 기동해 WASM/devtools endpoint가 준비된 뒤 Vite를
기동한다.

```bash
# 터미널 1: Dioxus hot-patch endpoint는 로컬 loopback으로만 연다.
cd rhwp-studio
npm run subsecond:install   # Cargo.toml 이 핀한 버전의 dioxus-cli 를 target/dioxus-cli 에 설치
npm run subsecond:serve     # dx serve --hot-patch (127.0.0.1:7711)

# 터미널 2: Studio 화면은 Vite가 제공하고, Dioxus endpoint를 프록시한다.
cd rhwp-studio
npm run dev:subsecond -- --host 0.0.0.0 --port 7700
```

최초 기동 뒤에는 터미널 1에서 `/`를 눌러 단축키 메뉴가 나타나는지 먼저 확인한다. 이 확인은
`subsecond:serve` 스크립트가 실제 대화형 모드로 실행됐는지 검증한다. 일반 Rust 저장은 자동 rebuild가
기본으로 켜져 있어 바로 감지하며, 필요할 때만 `r`로 전체 rebuild를 요청한다.

`0.0.0.0`은 Vite의 모든 NIC 수신 대기 주소다. 브라우저에는 이 서버의 실제 호스트 IP를 사용해
`http://<host-ip>:7700/`으로 접속한다. `7711`은 Vite의 `/_dioxus`, `/wasm` 프록시 전용이므로 외부에
직접 열지 않는다. 주소가 필요한 환경에서는 `hostname -I`로 현재 호스트 IP를 확인한다.
`0.0.0.0:7700`은 같은 네트워크의 접근을 허용하므로 신뢰할 수 있는 네트워크와 방화벽 정책에서만
사용한다.

정상 기동은 다음 상태로 판별한다.

- 터미널 1: `Serving your app: rhwp-subsecond` 뒤 `Build completed successfully`가 출력된다.
- 터미널 2: `Local`과 `Network` URL이 출력되고, Vite가 `0.0.0.0:7700`으로 수신 대기한다.
- 브라우저는 **7700** 포트를 연다. 7711을 직접 열면 Dioxus 개발 셸만 보이고 Studio는 표시되지 않는다.

다음 명령으로 바인딩과 HTTP 응답을 확인한다.

```bash
ss -ltnp | rg ':7700|:7711'
curl -fsS -o /dev/null -w 'vite=%{http_code}\n' http://127.0.0.1:7700/
curl -fsS -o /dev/null -w 'dioxus=%{http_code}\n' http://127.0.0.1:7711/
curl -fsS -o /dev/null -w 'vite-wasm=%{http_code}\n' http://127.0.0.1:7700/wasm/rhwp-subsecond_bg.wasm
```

기대값은 Vite가 `0.0.0.0:7700`, Dioxus가 `127.0.0.1:7711`, 세 `curl` 모두 `200`이다. 마지막
`vite-wasm`은 Studio가 Vite 프록시를 거쳐 개발용 WASM을 받는지 확인한다. 포트가 이미 사용 중이면 소유
프로세스와 작업 연관성을 먼저 확인한다. 다른 사용자의 개발 서버를 임의로 종료하지 않는다.

### hot-patch 동작 확인과 종료

1. 브라우저에서 `http://<host-ip>:7700/`을 열고 `WASM 로딩 중...` 화면이 끝난 뒤에 검증한다. 개발
   모드의 `window.__wasm` 객체는 초기화 전에 먼저 만들어질 수 있으므로, 객체 존재 여부나
   `getWasmModuleExports()`만으로 준비 완료를 판별하지 않는다. 개발용 런타임은 `main.ts`가
   `await wasm.initialize()`와 `CanvasView` 생성 뒤에만 동적으로 시작한다. (#4636, #4641)
2. `src/wasm_api/render_patch_boundary.rs`의 `hot_render_boundaries!` 목록에 배선된 렌더 경계 안의 Rust
   변경을 저장하고 터미널 1의 rebuild/patch 메시지를 확인한다. 목록 밖의 export, 타입 레이아웃 또는
   초기화 경로 변경은 hot-patch 대상이 아니며 전체 rebuild/새로고침이 필요할 수 있다.
3. 브라우저 콘솔에서 `[subsecond]` 진단과 Rust panic, 전역 오류를 확인한다. 화면 재도색은
   `RenderCodeReloadWatcher`가 렌더 코드 리비전 변경을 감지한 뒤 일어난다.
4. `patch-dispatched`는 패치 wasm을 runtime에 넘겼다는 뜻일 뿐, 비동기 fetch/instantiate까지 성공했다는
   뜻은 아니다. 실제 실패는 브라우저 콘솔의 panic 또는 `error`/`unhandledrejection`으로 판별한다.

세션 종료는 터미널 2의 Vite를 먼저 `Ctrl+C`로 끝내고, 이어 터미널 1의 `dx serve`를 `Ctrl+C`로 끝낸다.
다음 세션에서 같은 `npm run subsecond:serve`와 `npm run dev:subsecond -- --host 0.0.0.0 --port 7700`을
다시 실행한다.

### 지원 플랫폼 — Linux·macOS·WSL에서만 동작한다

`tools/rhwp-subsecond/build.rs` 는 `dx` 가 찾는 `deps/librhwp-dioxus.rlib` 별칭을 **심링크**로
만든다. 이 별칭의 대상(`librhwp.rlib`)은 이 빌드 스크립트가 끝난 뒤에야 생기므로 복사로 대체할 수
없고, 심링크 생성은 `#[cfg(unix)]` 뒤에 있다. 이 구현 조건은 Linux·macOS를 뜻하며, WSL도 Linux
환경으로 동작한다. 따라서 **Windows 네이티브 호스트에서는 핫패치가 동작하지 않는다.**

이때 겉으로 드러나는 증상은 "아무 일도 일어나지 않음"이다 — `subsecond:install` 성공,
`dx serve` 정상 출력, Vite 기동, `/_dioxus` 소켓 연결, 데브서버의 `HotReload` 수신까지 모두 정상이고
화면만 바뀌지 않는다. 그래서 Windows 네이티브 호스트에서 wasm32 대상으로 빌드하면 빌드 스크립트가
`cargo:warning` 한 줄을 남긴다.

### 실패를 어디서 읽는가

핫패치는 층이 여럿이라 "안 바뀐다"는 증상만으로는 어느 층이 멈췄는지 알 수 없다. 층별 신호는 다음과
같다.

| 층 | 실패 신호 | 보는 곳 |
|---|---|---|
| 빌드 프로파일 | **신호 없음** — 릴리스 프로파일이면 `HotFn::try_call` 이 조용히 원본을 부른다 (#4596) | 위 절의 두 조건 |
| 별칭 심링크 (`build.rs`) | `cargo:warning=rhwp-subsecond: …` | `subsecond:serve` 터미널 |
| `dx` 패치 링크 | dx 오류 출력 | `subsecond:serve` 터미널 |
| 메시지 판정 (`src/subsecond_dev.rs`) | `[subsecond] …` 진단 | 브라우저 콘솔 |
| wasm 패치 적용 (subsecond 크레이트 내부) | Rust panic + 전역 오류 경고 | 브라우저 콘솔 |

마지막 층에는 구조적인 한계가 있다. wasm32 에서 `subsecond::apply_patch` 는 patch wasm 의
fetch/compile/instantiate future 를 띄우고 **즉시** `Ok(())` 를 돌려주므로(subsecond 0.7.10
`src/lib.rs:551`, `:690`), 적용 성공 여부는 `applySubsecondDevtoolsMessage` 의 반환값이 될 수 없다.
그래서 그 반환값은 `patch-dispatched`("넘겼다")까지만 말하고 "적용됐다"고 말하지 않는다. future
안의 실패는 전부 `.unwrap()`/`panic!`(`lib.rs:578-582`)이라 다음 두 곳으로만 나온다.

- `console_error_panic_hook`(기본 feature)이 남기는 `console.error` 의 Rust panic 메시지
- panic 이 wasm trap 이 되어 microtask 경계를 넘은 전역 `error`/`unhandledrejection` 이벤트 —
  `rhwp-studio/src/core/subsecond-runtime.ts` 가 이를 듣고 "패치를 넘긴 뒤 오류가 도달했다"로 보고한다

브라우저 콘솔의 `[subsecond]` 진단은 개발 빌드에서만 나온다(`import.meta.env.DEV`).

### subsecond 핫패치 세션은 길이를 관리한다

`npm run dev:subsecond`(dx devserver + Vite)는 Rust 변경을 새로고침 없이 적용한다. 대신 **적용한
패치는 세션이 끝날 때까지 회수되지 않는다.** subsecond 는 이전 점프 테이블을 그대로 버리고, wasm 의
선형 메모리와 간접 함수 테이블은 `memory.grow`/`funcs.grow` 로 늘기만 할 뿐 줄어들 수 없다. 패치 한
건이 더하는 선형 메모리는 `(ceil(패치 byte / 64KiB) + 1) × 64KiB` 이고, 이 저장소의 디버그 베이스
모듈은 약 123MB 다. 패치 크기 자체는 이 저장소에서 아직 실측하지 않았다 — 상류는 패치가 8MB 를 넘는
일이 흔하다고만 적어 뒀다(`subsecond-0.7.10/src/lib.rs:604`).

- 핫패치 32건마다 브라우저 콘솔에 누적 경고(`[subsecond] 이 세션에 핫패치 …건(적용 요청 기준)이
  쌓였다`)가 나온다.
  경고에는 그 순간 실측한 wasm 선형 메모리 크기가 함께 붙는다. 경고를 보면 탭을 새로고침해 세션을 끊는다.
- 새로고침 없이 오래 끌면 편집 도중 `RangeError: WebAssembly.Memory.grow(): Unable to grow instance
  memory` 로 탭이 죽는다. 이 실패는 핫패치가 원인이라는 표시를 남기지 않는다.
- 회수는 플랫폼 제약이라 코드로 고칠 수 없다. 세션 길이로만 관리한다.

## OS별 참고

### macOS

- Apple Silicon과 Intel 환경에서 Homebrew 경로가 다를 수 있으므로 실행 파일 경로를 하드코딩하지 않는다.
- GUI 앱은 shell의 PATH를 상속하지 않을 수 있다. 확장이나 MCP 설정은 `which <command>` 결과를 확인한다.

### Linux

- 네이티브 라이브러리나 폰트 패키지가 필요한 테스트는 배포 대상 Linux와 같은 패키지를 설치한다.
- CI와 교차 검증은 임시 복제본보다 지정된 실제 작업 디렉터리를 사용한다.

### Windows

- PowerShell, `cmd`, SSH 기본 셸의 quoting과 PATH가 다르므로 CLI 변경은 필요한 셸에서 각각 확인한다.
- WSL 경로와 Windows 경로를 같은 명령에서 혼용하지 않는다.

## 로컬 전용 파일

다음 항목은 생성물 또는 비밀 정보이므로 Git에 커밋하지 않는다.

- `target/`, `pkg/`, `node_modules/`
- `.env*`의 토큰과 서버 주소
- 개인 SSH 키
- 라이선스상 재배포할 수 없는 로컬 폰트

공개 문서 예시는 `/Users/me/...`, `/home/me/...`, `C:\Users\me\...` 같은 일반 경로를 사용한다.
