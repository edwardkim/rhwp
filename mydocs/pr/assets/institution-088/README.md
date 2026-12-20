# 한컴 빈 네모 U+F02EA의 폭을 실제 공급 글꼴에서 조회

구미시 공공근로 신청서 2쪽의 빈 네모는 한컴 사적 영역 문자 U+F02EA입니다. 함초롬돋움에는 970/1000em 폭의 원본 글리프가 있지만, 해당 문자가 원본 글꼴 요청 목록에서 빠져 반각으로 계산됐습니다. 빈 네모 뒤의 한글이 아홉 줄에서 왼쪽으로 당겨지는 원인입니다.

기존 원본 기호 목록 끝에 U+F02EA를 추가합니다. 등록된 글꼴이 해당 코드의 글리프와 유효한 전진 폭을 제공하면 그 글꼴의 `hmtx` 값을 조판에 사용하고 문서의 자간을 적용합니다.

일반 빈 네모 □(U+25A1)는 별도 문자로 유지합니다. 기존 기호의 글꼴 탐색 순서를 유지하므로 선택된 프로그램에 해당 글리프가 없으면 기존 대체 계산을 따릅니다. 모든 글꼴에 함초롬돋움의 폭을 강제하지 않습니다.

## 전쪽 인쇄 비교

| 입력 | 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|
| gumi-public-work-form-2026 | 3 | 99.42516% (1쪽) | 98.94027% (1쪽) |

[Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv) · [측정 요약](metrics.json) · [인쇄 기록](print-receipts.json) · [출처](sources.json)

| 입력 | Native | WASM |
|---|---|---|
| gumi-public-work-form-2026 | 2쪽 99.92765% [대조](images/gumi-public-work-form-2026/native/review_002.png) · [겹침](images/gumi-public-work-form-2026/native/overlay_002.png) | 2쪽 99.55266% [대조](images/gumi-public-work-form-2026/wasm/review_002.png) · [겹침](images/gumi-public-work-form-2026/wasm/overlay_002.png) |

## 검증 조건과 재현 명령

검증 커밋 [`dac5489ad861`](https://github.com/seo-rii/rhwp/commit/dac5489ad861925629b51ec07931196c9747a8f5) · Linux x86_64 · 96 DPI · Print · PDFium · 실루엣 허용 거리 2px. 전쪽을 비교하고 문서별 페이지 수와 SHA-256을 확인했습니다.

기준 커밋 [`79a41d31a336`](https://github.com/edwardkim/rhwp/commit/79a41d31a336e2778406da6705b73ba9027b641f)에서 실패한 [회귀 검사](../../../../tests/cases/source_box_program_advance.rs) 2건이 수정 후 통과했습니다. Native Skia를 활성화해 빌드한 `librhwp.rlib`를 `rustc --test`로 연결해 해당 모듈을 독립 실행했습니다.

- `source_box_requests_a_program_but_literal_square_does_not`
- `source_box_uses_the_supplied_hmtx_at_both_source_spacings`

저장소 루트에서 해당 회귀 모듈과 전쪽 비교를 재현할 수 있습니다.

```sh
set -eu
checks="$(mktemp -d)"
build="$checks/build"
export CARGO_TARGET_DIR="$checks/target"
bin="$CARGO_TARGET_DIR/debug/rhwp"
cargo build --locked -p rhwp --bin rhwp --features native-skia
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-rust-test.mjs --cargo-test source_box_program_advance -- --features native-skia --locked
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
export CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_INCREMENTAL=1
python3 scripts/measure_render_diff_wasm.py --source-dir . --profile release --build-mode cdylib --output "$build" --package-dir "$build/pkg"
export RHWP_WASM_BUILD_MANIFEST="$build/build.json"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2022 --silhouette-only --pages 1-3 --file-target gumi-public-work-form-2026 tests/fixtures/institution-rendering/gumi-public-work-form-2026.hwpx pdf/institution-rendering/gumi-public-work-form-2026-hwpx-2020.pdf --out "$checks/native"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2022 --silhouette-only --pages 1-3 --file-target gumi-public-work-form-2026 tests/fixtures/institution-rendering/gumi-public-work-form-2026.hwpx pdf/institution-rendering/gumi-public-work-form-2026-hwpx-2020.pdf --out "$checks/wasm" --wasm-pkg "$build/pkg"
```

실행 파일 SHA-256은 `a9e34dba4033a0824906f6b9e7f36bbe978ec3d25e527b8faaac1e0f949faf81`, WASM은 `f047df9357a3fc975aedbeaac8a8e10439facde75f7d8ce4a712bb0c32476ef5`, JS는 `e5728a946cd90b6767c91821f2f0dad5d28c274879562cf16c1d6899f8ef61b2`입니다.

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
- 최소 글꼴 환경에서 `cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast`로 14,993건을 실행했습니다.
- Native Skia의 라이브러리 검사 4036건, CI 지정 통합 모듈 21개의 검사 220건, 이번에 추가한 모듈의 검사 2건을 통과했습니다.
- 로컬 release-test 프로필은 빌드 자원에 맞춰 opt-level 1, codegen-units 64를 사용했습니다.

호스트의 Linux 6.1은 Landlock ABI 2를 지원합니다. 첫 전체 실행에서 14,978건이 통과하고 15건이 실패했습니다. 저장소 설정에 따라 제외된 45건은 실행 수에 포함하지 않았습니다.

Landlock ABI 3 이상이 필요한 PDF 검사 15건과 Native Skia의 PDF 그리기 검사 4건은 네트워크를 차단한 Linux 6.12 QEMU에서 일반 사용자 권한으로 재실행했습니다. 검사 실행 파일과 CLI의 SHA-256이 호스트와 일치하는지 확인했고, 해당 검사 모두 통과했습니다. PDF 격리 설정과 기대값은 그대로 유지했습니다.

렌더링 측정 후 테스트 파일의 모듈 문서 주석에 비교 수치와 근거를 기록했습니다. 테스트 본문과 제품 소스가 같은지 대조했고, [주석을 포함한 커밋](https://github.com/seo-rii/rhwp/commit/b499e10ad9623194aad1497aa63c8ea4799e6133)에서 전체 Rust 검사를 진행했습니다.

## 출처

### 신청서 및 개인정보이용제공동의서(서식)(2026하)

구미시 · 2026-07-15 · [게시물](https://www.gumi.go.kr/wonpyeong1/board/post/view.do?bcIdx=1&idx=839207&mid=0201000000) · [첨부](https://www.gumi.go.kr/common/file/download.do?atchFileId=9B144B7C0580E37C222DD18CCD6A6D2D71ADD526A08E0FE9855225BF5A229F3A&fileSn=125EB0AE64ED2AE7001CFD6CFA9E31E8) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

[원본](../../../../tests/fixtures/institution-rendering/gumi-public-work-form-2026.hwpx) · [한컴 2020 Print PDF](../../../../pdf/institution-rendering/gumi-public-work-form-2026-hwpx-2020.pdf)

최초 조사에서 Native 출력은 3쪽, 인쇄본은 3쪽이었습니다. 대응하는 쪽 중 최저는 2쪽 97.90050%입니다.
