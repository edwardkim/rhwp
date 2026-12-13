# 경기천년바탕 Regular와 경기천년제목 Bold의 원본 글자 폭 적용

용인문화원 신청서 4쪽의 제목과 표 본문이 가로로 길어집니다. 표시용 CFF 웹폰트의 폭을 원본 TrueType 폭과 구분하는 과정에서 두 서체의 원본 폭 표를 찾지 못해 모든 한글을 1em으로 계산했습니다. 실제로는 ‘개’와 ‘인’처럼 같은 서체 안에서도 음절마다 폭이 다릅니다.

[경기도 서체 안내](https://www.gg.go.kr/contents/contents.do?ciIdx=679&menuId=2457)의 [공식 배포본](https://www.gg.go.kr/uploads/CONTENTS/site/gg/Gyeonggi_font_OTF_TTF_0602.zip)에 포함된 두 TTF의 `cmap`과 `hmtx`에서 폭을 추출합니다. 한글은 다른 두 자모를 바꾸어도 폭이 같은 경우에만 묶어 저장합니다. 원본 TTF 파일은 글꼴 내부의 PostScript 이름과 파일 자체의 SHA-256으로 식별합니다.

- `GyeonggiBatangR`의 SHA-256은 `bb6c078983dc2f4e1db2c3e3c307f3408805fda1347903e1ba20c7e99968c3b3`입니다.
- `GyeonggiTitleB`의 SHA-256은 `f490194d9bf161f70076d01c9fb0a24d0019a324102de46c5fef579188ee96e6`입니다.

각 서체에서 한글 완성형 11,172자, 인쇄 가능한 ASCII 95자, 가운뎃점과 참고표의 폭만 추가합니다. 반각 공백 규칙과 표시용 글꼴 선택은 유지합니다. 글꼴 파일이나 윤곽은 포함하지 않으며 대체 서체의 굵기 차이는 남을 수 있습니다.

## 전쪽 인쇄 비교

| 입력 | 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|
| yongin-culture-application-2026 | 4 | 98.39002% (4쪽) | 98.48021% (4쪽) |

[Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv) · [측정 요약](metrics.json) · [인쇄 기록](print-receipts.json) · [출처](sources.json)

| 입력 | Native | WASM |
|---|---|---|
| yongin-culture-application-2026 | 4쪽 98.39002% [대조](images/yongin-culture-application-2026/native/review_004.png) · [겹침](images/yongin-culture-application-2026/native/overlay_004.png) | 4쪽 98.48021% [대조](images/yongin-culture-application-2026/wasm/review_004.png) · [겹침](images/yongin-culture-application-2026/wasm/overlay_004.png) |

## 검증 조건과 재현 명령

검증 커밋 [`0f3bc355bda6`](https://github.com/seo-rii/rhwp/commit/0f3bc355bda6347e077c1d00eeaa45d69fe0273b) · Linux x86_64 · 96 DPI · Print · PDFium · 실루엣 허용 거리 2px. 전쪽을 비교하고 문서별 페이지 수와 SHA-256을 확인했습니다.

기준 커밋 [`79a41d31a336`](https://github.com/edwardkim/rhwp/commit/79a41d31a336e2778406da6705b73ba9027b641f)에서 실패한 [회귀 검사](../../../../tests/cases/gyeonggi_source_advances.rs) 2건이 수정 후 통과했습니다. Native Skia를 활성화해 빌드한 `librhwp.rlib`를 `rustc --test`로 연결해 해당 모듈을 독립 실행했습니다.

- `gyeonggi_advances_match_uncompressed_source_hmtx`
- `gyeonggi_source_hangul_and_half_space_survive_display_substitution`

저장소 루트에서 해당 회귀 모듈과 전쪽 비교를 재현할 수 있습니다.

```sh
set -eu
checks="$(mktemp -d)"
build="$checks/build"
export CARGO_TARGET_DIR="$checks/target"
bin="$CARGO_TARGET_DIR/debug/rhwp"
cargo build --locked -p rhwp --bin rhwp --features native-skia
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-rust-test.mjs --cargo-test gyeonggi_source_advances -- --features native-skia --locked
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
export CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_INCREMENTAL=1
python3 scripts/measure_render_diff_wasm.py --source-dir . --profile release --build-mode cdylib --output "$build" --package-dir "$build/pkg"
export RHWP_WASM_BUILD_MANIFEST="$build/build.json"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2024 --silhouette-only --pages 1-4 --file-target yongin-culture-application-2026 tests/fixtures/institution-rendering/yongin-culture-application-2026.hwpx pdf/institution-rendering/yongin-culture-application-2026-hwpx-2024.pdf --out "$checks/native"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2024 --silhouette-only --pages 1-4 --file-target yongin-culture-application-2026 tests/fixtures/institution-rendering/yongin-culture-application-2026.hwpx pdf/institution-rendering/yongin-culture-application-2026-hwpx-2024.pdf --out "$checks/wasm" --wasm-pkg "$build/pkg"
```

실행 파일 SHA-256은 `3581673c8d353ec6227200a831fe3316dceaba76c51b3a0341d981d6afed8a0b`, WASM은 `cd67fd51581667778d81a80ff504a8b8f5535c1f3e6ee6e6cc61cf982b3ddad6`, JS는 `e5728a946cd90b6767c91821f2f0dad5d28c274879562cf16c1d6899f8ef61b2`입니다.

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

렌더링 측정 후 테스트 파일의 모듈 문서 주석에 비교 수치와 근거를 기록했습니다. 테스트 본문과 제품 소스가 같은지 대조했고, [주석을 포함한 커밋](https://github.com/seo-rii/rhwp/commit/635b0596e31d477c314f9aa0b8e84043c787c2d2)에서 전체 Rust 검사를 진행했습니다.

## 출처

### 용인문화원 입사지원서(양식)

용인시 · 2026-10-23 · [게시물](https://www.yongin.go.kr/user/bbs/BD_selectBbs.do?q_bbsCode=1001&q_bbscttSn=20261023151332455&q_clCode=1) · [첨부](https://www.yongin.go.kr/component/file/ND_fileDownload.do?q_fileSn=523551&q_fileId=29863b90-f2d3-46e7-9eda-9f509e2ecd2e) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

[원본](../../../../tests/fixtures/institution-rendering/yongin-culture-application-2026.hwpx) · [한컴 2024 Print PDF](../../../../pdf/institution-rendering/yongin-culture-application-2026-hwpx-2024.pdf)

최초 조사에서 Native 출력은 4쪽, 인쇄본은 4쪽이었습니다. 대응하는 쪽 중 최저는 4쪽 90.15878%입니다.
