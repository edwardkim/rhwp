# 양재다운명조M의 한글 이름을 기존 영문 글자 폭 표에 연결

서울특별시남부교육지원청 특수교육 방과후교실 사업수행 신청서 4쪽에서 일정표 아래 안내 두 줄의 글자 위치가 어긋납니다. 문서가 지정한 ‘양재다운명조M’의 글자 폭은 이미 `Yj DWMMOOGJO` 이름으로 들어 있었지만 두 이름을 연결하지 못해 참고표와 숫자는 반각, 한글은 전각으로 계산했습니다.

글꼴 이름을 해석할 때 ‘양재다운명조M’을 기존 `Yj DWMMOOGJO` 폭 표로 연결합니다. 참고표, 공백, 숫자와 한글이 섞인 문장에서 장평과 자간을 적용한 뒤에도 두 이름으로 조회한 글자 위치가 일치하도록 합니다.

해당 이름의 폭 조회만 바꿉니다. 문서의 글꼴 선언, 표시용 글꼴 선택, 다른 양재 서체의 처리와 공백 규칙은 유지합니다.

## 전쪽 인쇄 비교

| 입력 | 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|
| seoul-south-special-program-form-2026 | 9 | 99.24242% (9쪽) | 99.05206% (1쪽) |

[Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv) · [측정 요약](metrics.json) · [인쇄 기록](print-receipts.json) · [출처](sources.json)

| 입력 | Native | WASM |
|---|---|---|
| seoul-south-special-program-form-2026 | 4쪽 99.88411% [대조](images/seoul-south-special-program-form-2026/native/review_004.png) · [겹침](images/seoul-south-special-program-form-2026/native/overlay_004.png) | 4쪽 99.94367% [대조](images/seoul-south-special-program-form-2026/wasm/review_004.png) · [겹침](images/seoul-south-special-program-form-2026/wasm/overlay_004.png) |

## 검증 조건과 재현 명령

검증 커밋 [`d91bedcfeb88`](https://github.com/seo-rii/rhwp/commit/d91bedcfeb885aec823ec53d14274ddbb52d7df0) · Linux x86_64 · 96 DPI · Print · PDFium · 실루엣 허용 거리 2px. 전쪽을 비교하고 문서별 페이지 수와 SHA-256을 확인했습니다.

기준 커밋 [`79a41d31a336`](https://github.com/edwardkim/rhwp/commit/79a41d31a336e2778406da6705b73ba9027b641f)에서 실패한 [회귀 검사](../../../../tests/cases/yangjae_downmyeongjo_metric_alias.rs) 1건이 수정 후 통과했습니다. Native Skia를 활성화해 빌드한 `librhwp.rlib`를 `rustc --test`로 연결해 해당 모듈을 독립 실행했습니다.

- `yangjae_downmyeongjo_uses_the_program_widths_at_both_source_spacings`

저장소 루트에서 해당 회귀 모듈과 전쪽 비교를 재현할 수 있습니다.

```sh
set -eu
checks="$(mktemp -d)"
build="$checks/build"
export CARGO_TARGET_DIR="$checks/target"
bin="$CARGO_TARGET_DIR/debug/rhwp"
cargo build --locked -p rhwp --bin rhwp --features native-skia
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-rust-test.mjs --cargo-test yangjae_downmyeongjo_metric_alias -- --features native-skia --locked
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
export CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_INCREMENTAL=1
python3 scripts/measure_render_diff_wasm.py --source-dir . --profile release --build-mode cdylib --output "$build" --package-dir "$build/pkg"
export RHWP_WASM_BUILD_MANIFEST="$build/build.json"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2024 --silhouette-only --pages 1-9 --file-target seoul-south-special-program-form-2026 tests/fixtures/institution-rendering/seoul-south-special-program-form-2026.hwpx pdf/institution-rendering/seoul-south-special-program-form-2026-hwpx-2024.pdf --out "$checks/native"
python3 scripts/visual_sweep.py --rhwp-bin "$bin" --page-workers 2 --dpi 96 --compat 2024 --silhouette-only --pages 1-9 --file-target seoul-south-special-program-form-2026 tests/fixtures/institution-rendering/seoul-south-special-program-form-2026.hwpx pdf/institution-rendering/seoul-south-special-program-form-2026-hwpx-2024.pdf --out "$checks/wasm" --wasm-pkg "$build/pkg"
```

실행 파일 SHA-256은 `0aef679192595c8fd8f5823f60742a7739b2f624370289151783418dd970a36c`, WASM은 `52474256468c1bcf9bb483c8d67015173d4c5811130e32140507b963875b34bb`, JS는 `e5728a946cd90b6767c91821f2f0dad5d28c274879562cf16c1d6899f8ef61b2`입니다.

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

렌더링과 전체 회귀 검사는 같은 소스에서 수행했습니다. 이후 테스트 파일에 비교 수치와 출처를 기록한 모듈 문서 주석만 추가했고 해당 버전에서 Rust 린트를 다시 통과했습니다.

## 출처

### 2026. 특수교육대상학생 방과후교실 운영 지역기관 모집 홍보 · 붙임2 사업수행 신청서

서울특별시남부교육지원청 · 2026-04-28 · [게시물](https://nbedu.sen.go.kr/CMS/admininfo/admininfo01/admininfo0102/1355649_4146.html) · [첨부](https://nbedu.sen.go.kr/CMS/admininfo/admininfo01/admininfo0102/__icsFiles/afieldfile/2026/04/28/%EB%B6%99%EC%9E%842%20%EC%82%AC%EC%97%85%EC%88%98%ED%96%89%20%EC%8B%A0%EC%B2%AD%EC%84%9C.hwpx) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

[원본](../../../../tests/fixtures/institution-rendering/seoul-south-special-program-form-2026.hwpx) · [한컴 2024 Print PDF](../../../../pdf/institution-rendering/seoul-south-special-program-form-2026-hwpx-2024.pdf)

최초 조사에서 Native 출력은 9쪽, 인쇄본은 9쪽이었습니다. 대응하는 쪽 중 최저는 4쪽 97.02521%입니다.
