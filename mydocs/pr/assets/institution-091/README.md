# 한 문단에서 떠 있는 표와 인라인 표 사이의 간격 보존

교육부 내신평가 부정행위 대응 자료 첫 쪽에서 떠 있는 표 다음에 인라인 표가 이어집니다. 인라인 표의 위치를 계산할 때 앞 표의 오프셋과 바깥 여백을 포함한 4,289 HU가 누락됐습니다.

인라인 표가 한 줄을 차지하고 다음 문단의 저장 위치까지 일치하면, 앞 표가 여백을 포함해 차지한 높이를 별도로 반영합니다.

두 표가 함께 놓이는지와 뒤 문단의 상대 위치를 확인합니다. 본문이 이동해도 문서의 절대 좌표에 배치를 고정하지 않습니다.

## 전쪽 인쇄 비교

| 입력 | 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|
| moe-grading-standards-2026 | 5 | 99.61550% (5쪽) | 99.18543% (5쪽) |

[Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv) · [측정 요약](metrics.json) · [인쇄 기록](print-receipts.json) · [출처](sources.json)

| 입력 | Native | WASM |
|---|---|---|
| moe-grading-standards-2026 | 1쪽 99.98485% [대조](images/moe-grading-standards-2026/native/review_001.png) · [겹침](images/moe-grading-standards-2026/native/overlay_001.png) | 1쪽 99.98353% [대조](images/moe-grading-standards-2026/wasm/review_001.png) · [겹침](images/moe-grading-standards-2026/wasm/overlay_001.png) |

## 검증 조건과 재현 명령

검증 커밋 [`a9b79d81adef`](https://github.com/seo-rii/rhwp/commit/a9b79d81adef7682c7de40526007bec13cde5e05) · Linux x86_64 · 96 DPI · Print · PDFium · 실루엣 허용 거리 2px. 전쪽을 비교하고 문서별 페이지 수와 SHA-256을 확인했습니다.

기준 커밋 [`79a41d31a336`](https://github.com/edwardkim/rhwp/commit/79a41d31a336e2778406da6705b73ba9027b641f)에서 실패한 [회귀 검사](../../../../tests/cases/mixed_float_inline_table_flow.rs) 1건이 수정 후 통과했습니다. Native Skia를 활성화해 빌드한 `librhwp.rlib`를 `rustc --test`로 연결해 해당 모듈을 독립 실행했습니다.

- `release_schedule_clears_the_float_and_precedes_the_title`

저장소 루트에서 해당 회귀 모듈과 전쪽 비교를 재현할 수 있습니다.

```sh
set -eu
checks="$(mktemp -d)"
build="$checks/build"
export CARGO_TARGET_DIR="$checks/target"
bin="$CARGO_TARGET_DIR/debug/rhwp"
cargo build --locked -p rhwp --bin rhwp --features native-skia
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-rust-test.mjs --cargo-test mixed_float_inline_table_flow -- --features native-skia --locked
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
export CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_INCREMENTAL=1
python3 scripts/measure_render_diff_wasm.py --source-dir . --profile release --build-mode cdylib --output "$build" --package-dir "$build/pkg"
export RHWP_WASM_BUILD_MANIFEST="$build/build.json"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2022 --silhouette-only --pages 1-5 --file-target moe-grading-standards-2026 tests/fixtures/institution-rendering/moe-grading-standards-2026.hwpx pdf/institution-rendering/moe-grading-standards-2026-hwpx-2020.pdf --out "$checks/native"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2022 --silhouette-only --pages 1-5 --file-target moe-grading-standards-2026 tests/fixtures/institution-rendering/moe-grading-standards-2026.hwpx pdf/institution-rendering/moe-grading-standards-2026-hwpx-2020.pdf --out "$checks/wasm" --wasm-pkg "$build/pkg"
```

실행 파일 SHA-256은 `9c431d9c12030b5dca4e194e0d57fd3e43183abcaf003917cbaa6b5e4e1a93c2`, WASM은 `c24f0393888e37517e68b6d6ca2467864d2ab954f816e3d753669fd6ffe1da32`, JS는 `e5728a946cd90b6767c91821f2f0dad5d28c274879562cf16c1d6899f8ef61b2`입니다.

## 공통 회귀 검사

행정업무운영 편람 Native 383쪽을 한 번에 출력해 저장소의 `visual_sweep_handbook.compare`로 기존 정본과 비교했습니다. 기준 하락은 0쪽이고 최저는 130쪽 99.96506%입니다. [전쪽 TSV](book.tsv) · 130쪽 [대조](images/handbook/native/review_130.png) · [겹침](images/handbook/native/overlay_130.png)

기여자 공통 문서 4종을 Native와 fresh WASM에서 각각 비교해 8건 모두 통과했습니다. [전쪽 TSV](contributor.tsv)

| 문서 ID | 출력 | 최저 | 대표 쪽 |
|---|---|---:|---|
| 52ee61fe7201e36b | native | 100.00000% | 1쪽 [대조](images/52ee61fe7201e36b/native/review_001.png) · [겹침](images/52ee61fe7201e36b/native/overlay_001.png) |
| 52ee61fe7201e36b | wasm | 100.00000% | 1쪽 [대조](images/52ee61fe7201e36b/wasm/review_001.png) · [겹침](images/52ee61fe7201e36b/wasm/overlay_001.png) |
| 59f6ab1155623bda | native | 100.00000% | 1쪽 [대조](images/59f6ab1155623bda/native/review_001.png) · [겹침](images/59f6ab1155623bda/native/overlay_001.png) |
| 59f6ab1155623bda | wasm | 100.00000% | 1쪽 [대조](images/59f6ab1155623bda/wasm/review_001.png) · [겹침](images/59f6ab1155623bda/wasm/overlay_001.png) |
| cdacd874b6e6ac66 | native | 99.99756% | 1쪽 [대조](images/cdacd874b6e6ac66/native/review_001.png) · [겹침](images/cdacd874b6e6ac66/native/overlay_001.png) |
| cdacd874b6e6ac66 | wasm | 99.99756% | 1쪽 [대조](images/cdacd874b6e6ac66/wasm/review_001.png) · [겹침](images/cdacd874b6e6ac66/wasm/overlay_001.png) |
| d03a9dde3d5dc7ac | native | 100.00000% | 1쪽 [대조](images/d03a9dde3d5dc7ac/native/review_001.png) · [겹침](images/d03a9dde3d5dc7ac/native/overlay_001.png) |
| d03a9dde3d5dc7ac | wasm | 100.00000% | 1쪽 [대조](images/d03a9dde3d5dc7ac/wasm/review_001.png) · [겹침](images/d03a9dde3d5dc7ac/wasm/overlay_001.png) |

## 빌드와 테스트

- Rust 1.93.1에서 `cargo fmt --all -- --check`, 기본 및 wasm32 Clippy, workspace build와 전체 타깃 Clippy, Rust 테스트 등록 검사를 통과했습니다.
- 최소 글꼴 환경에서 `cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast`로 14,992건을 실행했습니다.
- Native Skia의 라이브러리 검사 4036건, CI 지정 통합 모듈 21개의 검사 220건, 이번에 추가한 모듈의 검사 1건을 통과했습니다.
- 로컬 release-test 프로필은 빌드 자원에 맞춰 opt-level 1, codegen-units 64를 사용했습니다.

호스트의 Linux 6.1은 Landlock ABI 2를 지원합니다. 첫 전체 실행에서 14,977건이 통과하고 15건이 실패했습니다. 저장소 설정에 따라 제외된 45건은 실행 수에 포함하지 않았습니다.

Landlock ABI 3 이상이 필요한 PDF 검사 15건과 Native Skia의 PDF 그리기 검사 4건은 네트워크를 차단한 Linux 6.12 QEMU에서 일반 사용자 권한으로 재실행했습니다. 검사 실행 파일과 CLI의 SHA-256이 호스트와 일치하는지 확인했고, 해당 검사 모두 통과했습니다. PDF 격리 설정과 기대값은 그대로 유지했습니다.

렌더링 측정 후 테스트 파일의 모듈 문서 주석에 비교 수치와 근거를 기록했습니다. 테스트 본문과 제품 소스가 같은지 대조했고, [주석을 포함한 커밋](https://github.com/seo-rii/rhwp/commit/71098409d91263f106e15eadbc07746183abd95f)에서 전체 Rust 검사를 진행했습니다.

## 출처

### 중등학교 내신평가 스마트기기 활용 부정행위 대응 방안 발표

교육부 · 2026-11-24 · [게시물](https://www.moe.go.kr/boardCnts/viewRenew.do?boardID=294&boardSeq=107814&lev=0&m=020402&s=moe) · [첨부](https://www.moe.go.kr/boardCnts/fileDown.do?m=020402&s=moe&fileSeq=dfb10b3ba57d97a81978f9d20d32fc41) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

[원본](../../../../tests/fixtures/institution-rendering/moe-grading-standards-2026.hwpx) · [한컴 2020 Print PDF](../../../../pdf/institution-rendering/moe-grading-standards-2026-hwpx-2020.pdf)

최초 조사에서 Native 출력은 5쪽, 인쇄본은 5쪽이었습니다. 대응하는 쪽 중 최저는 1쪽 32.58097%입니다.
