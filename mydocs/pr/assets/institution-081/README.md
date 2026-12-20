# 안내문 옆의 빈 셀 때문에 마지막 행이 다음 쪽으로 넘어가는 문제 수정

교육부 인재양성 부트캠프 자료 8쪽에 2,151 HU가 남았지만 마지막 행의 선언 높이는 2,165 HU입니다. 글이 있는 셀 옆에 표시할 내용이 없는 셀이 붙으면 기존 단일 셀용 검사에서 빠져 9쪽이 생겼습니다.

마지막 안내문 오른쪽의 빈 셀에 그릴 내용이 없는지 확인한 뒤 실제로 표시할 높이가 현재 쪽에 들어가는지 판단합니다.

빈 셀에 내용이나 그려야 할 장식이 있으면 기존 높이를 유지합니다. 남은 높이에 일괄 여유를 더하지 않습니다.

## 전쪽 인쇄 비교

| 입력 | 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|
| moe-talent-bootcamp-2026 | 8 | 99.70145% (6쪽) | 99.14425% (6쪽) |

[Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv) · [측정 요약](metrics.json) · [인쇄 기록](print-receipts.json) · [출처](sources.json)

| 입력 | Native | WASM |
|---|---|---|
| moe-talent-bootcamp-2026 | 8쪽 99.88266% [대조](images/moe-talent-bootcamp-2026/native/review_008.png) · [겹침](images/moe-talent-bootcamp-2026/native/overlay_008.png) | 8쪽 99.28284% [대조](images/moe-talent-bootcamp-2026/wasm/review_008.png) · [겹침](images/moe-talent-bootcamp-2026/wasm/overlay_008.png) |

## 검증 조건과 재현 명령

검증 커밋 [`3f5ff97cd7a9`](https://github.com/seo-rii/rhwp/commit/3f5ff97cd7a9cb0a9af9a674f42a6580bdddf614) · Linux x86_64 · 96 DPI · Print · PDFium · 실루엣 허용 거리 2px. 전쪽을 비교하고 문서별 페이지 수와 SHA-256을 확인했습니다.

기준 커밋 [`79a41d31a336`](https://github.com/edwardkim/rhwp/commit/79a41d31a336e2778406da6705b73ba9027b641f)에서 실패한 [회귀 검사](../../../../tests/cases/bootcamp_table_terminal_note.rs) 1건이 수정 후 통과했습니다. Native Skia를 활성화해 빌드한 `librhwp.rlib`를 `rustc --test`로 연결해 해당 모듈을 독립 실행했습니다.

- `trailing_blank_cell_keeps_bootcamp_note_with_last_entry`

저장소 루트에서 해당 회귀 모듈과 전쪽 비교를 재현할 수 있습니다.

```sh
set -eu
checks="$(mktemp -d)"
build="$checks/build"
export CARGO_TARGET_DIR="$checks/target"
bin="$CARGO_TARGET_DIR/debug/rhwp"
cargo build --locked -p rhwp --bin rhwp --features native-skia
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-rust-test.mjs --cargo-test bootcamp_table_terminal_note -- --features native-skia --locked
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
export CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_INCREMENTAL=1
python3 scripts/measure_render_diff_wasm.py --source-dir . --profile release --build-mode cdylib --output "$build" --package-dir "$build/pkg"
export RHWP_WASM_BUILD_MANIFEST="$build/build.json"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2022 --silhouette-only --pages 1-8 --file-target moe-talent-bootcamp-2026 tests/fixtures/institution-rendering/moe-talent-bootcamp-2026.hwpx pdf/institution-rendering/moe-talent-bootcamp-2026-hwpx-2020.pdf --out "$checks/native"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2022 --silhouette-only --pages 1-8 --file-target moe-talent-bootcamp-2026 tests/fixtures/institution-rendering/moe-talent-bootcamp-2026.hwpx pdf/institution-rendering/moe-talent-bootcamp-2026-hwpx-2020.pdf --out "$checks/wasm" --wasm-pkg "$build/pkg"
```

실행 파일 SHA-256은 `d46d60e1d4514fb9db8eb223d33c1853bebfaa6b2a0a805c958bcf2d75371875`, WASM은 `32cc42bbd5c76985b4f9f708749ca0dfa4a9e580e3cb30ed0f54e06ec03d8b93`, JS는 `e5728a946cd90b6767c91821f2f0dad5d28c274879562cf16c1d6899f8ef61b2`입니다.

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

호스트의 Linux 6.1은 Landlock ABI 2를 지원합니다. 첫 전체 실행에서 14,970건이 통과하고 22건이 실패했습니다. 저장소 설정에 따라 제외된 45건은 실행 수에 포함하지 않았습니다.

검사 환경에서 누락한 C#·Swift 바인딩과 임시 복사본의 쓰기 권한을 복구하고 같은 실행 파일로 7건을 다시 실행해 통과했습니다.

Landlock ABI 3 이상이 필요한 PDF 검사 15건과 Native Skia의 PDF 그리기 검사 4건은 네트워크를 차단한 Linux 6.12 QEMU에서 일반 사용자 권한으로 재실행했습니다. 검사 실행 파일과 CLI의 SHA-256이 호스트와 일치하는지 확인했고, 해당 검사 모두 통과했습니다. PDF 격리 설정과 기대값은 그대로 유지했습니다.

## 출처

### 2027년 첨단산업·청년도약 인재양성 부트캠프 운영계획 공고 안내

교육부 · 2026-12-08 · [게시물](https://www.moe.go.kr/boardCnts/viewRenew.do?boardID=294&boardSeq=108020&lev=0&m=020402&s=moe) · [첨부](https://www.moe.go.kr/boardCnts/fileDown.do?m=020402&s=moe&fileSeq=344cebeab0cbaaf747d78f65087c953f) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

[원본](../../../../tests/fixtures/institution-rendering/moe-talent-bootcamp-2026.hwpx) · [한컴 2020 Print PDF](../../../../pdf/institution-rendering/moe-talent-bootcamp-2026-hwpx-2020.pdf)

최초 조사에서 Native 출력은 9쪽, 인쇄본은 8쪽이었습니다. 대응하는 쪽 중 최저는 8쪽 99.43052%입니다.
