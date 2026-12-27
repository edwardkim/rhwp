# 통합 후보 로컬 검증

macOS에서 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6`를 기준으로 `f6c071c43d161d68b77876be982bd470f93eb013`를 검증했다. 제품 소스가 바뀐 뒤 조판·편집 검사와 두 렌더러의 출력을 다시 확인했다.

| 항목 | 결과 |
|---|---|
| 저장소 테스트 목록과 등급 | 3,175개 소스, 통합 대상 48개, 단위 검사 4,091개 |
| 글꼴 격리 사전 검사 | 통과. Rust 회귀에만 격리를 적용했다. |
| 관련 Rust 검사 6개 모듈 | 29개 통과 |
| 전체 nextest | 16,372개 통과, 43개 생략 |
| Native Skia 라이브러리 | 4,038개 통과, 11개 생략 |
| Native Skia 통합 검사 | CI의 21개 모듈 모두 실행, 합계 222개 통과 |
| Rust 공통 검사 | fmt, Clippy 세 경로, workspace 빌드, 문서 검사 통과 |
| Studio | 타입 검사 2종, 단위 검사 3,112개 통과, 2개 생략 |
| Chrome | [편집 동작 28건](browser/final.tsv) 통과, [반복 저장 20건](roundtrip/README.md) 통과 |
| CI 정의 | actionlint, 관련 Node 493개와 Python 306개 통과. [전송 중단·복구 실험](retry.json) |

## 실행 방법

두 빌드가 같은 이름의 CLI를 덮어쓰지 않도록 Cargo 산출물 위치를 분리했다. 일반 빌드의 CLI와 nextest 빌드의 CLI는 해시가 달라 추가 검사를 했다. Cargo의 빌드 기록에서 소스 경로·기능·프로필은 같고 의존성 빌드가 달랐다. 전체 회귀 시작 전 생성된 nextest 실행 파일과 종료 시 CLI는 SHA-256 `6ad7d02d7d07c3dff6a972bcff50d28477a4a7647f9431ad47012afdada5ec14`로 일치했고 native-skia 기능은 꺼져 있었다. Rust의 기본 글꼴 전용 검사에서는 사용자 글꼴과 추가 글꼴 캐시를 차단했다. 아래 명령은 저장소 루트 기준이다.

~~~sh
cargo fmt --all -- --check
cargo build --locked --profile release-test --bin rhwp
cargo nextest run --locked --cargo-profile release-test --tests --test-threads 6 --no-fail-fast
cargo test --locked --profile release-test --features native-skia --lib
cargo clippy --locked -- -D warnings
cargo clippy --locked -p rhwp --lib --target wasm32-unknown-unknown -- -D warnings
cargo build --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --doc
~~~

Studio는 `f2623c2dcb` 이후 소스와 테스트에 변경이 없음을 확인한 뒤 당시 실행한 `tsc --noEmit`, `tsc --noEmit -p tsconfig.ci-unit.json`, `npm test` 결과를 사용했다. CI 파일과 관련 테스트도 `d75c4253e7` 이후 그대로다. 두 워크플로에 actionlint를 실행하고 분류·정책·재사용·리뷰 연결·Rust 목록 관련 Node 검사와 `python -m unittest discover -s scripts/tests -p 'test_*workflow.py'`를 실행했다.

## 보호 문서와 인쇄 대조

- Native Skia CLI는 `cargo build --locked --profile release-test --features native-skia --bin rhwp`로 빌드했다. SHA-256은 `029352fddaa921f96c71761eb52dda01a8fbee34dd9f18ad26fbaad713fc3b5b`이다.
- fresh WASM은 Mac에서 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 빌드했다. Docker 최적화 빌드는 수행하지 않았다. SHA-256은 `36261ad9db9c2ac771307837f9b10607f84419f9d66ce669b1b089a1b0a104db`이다.
- Visual Sweep은 문서별 글꼴 공급과 호환 세대, 96 DPI 인쇄 프로필에서 실행했다. sample10의 WASM 첫 쪽에서 oracle.gif, rdb02.gif, s1.jpg와 실제 렌더링을 먼저 대조했다. 편람 HWP·HWPX 전체를 포함했다.
- [정본](../visual-protected-baseline/final.tsv)의 24종, 각 2,632쪽, [5,264개 판정](protected.tsv)에서 최저는 native 98.81%（issue7905 2쪽）와 wasm 98.82%（issue7905 2쪽）다. [입력 및 측정 해시](protected.json)를 함께 기록했다.
- 5,263개는 공식 표시값과 같다. [농업직업교육 보고서 WASM 211쪽](agri211/README.md)은 공식 표시값과 0.01%p 차이가 있다. 같은 조건에서 기준판과 후보의 RGB 차이는 0픽셀이다. 정본을 유지했다.
- [노동조합 보고서](kli/README.md) · [빈 쪽 3종과 인접 문서](blank-pages/README.md) · [Studio 실제 출력](consumers/README.md)

## Native Skia 실행 내역

각 모듈을 `node scripts/run-rust-test.mjs --cargo-test <module> -- --profile release-test --features native-skia`로 실행하고 실제 통과 건수를 확인했다.

| 모듈 | 통과 | 생략 |
|---|---:|---:|
| `cli_exit_codes_native` | 3 | 0 |
| `issue_1144_native` | 1 | 0 |
| `issue_2225_missing_picture_placeholder` | 2 | 0 |
| `render_p37_direct_pdf_export` | 51 | 0 |
| `issue_7950_pdf_paint` | 4 | 0 |
| `issue_2083_hide_fill_page_background` | 1 | 0 |
| `issue_2292_chart_png_clip` | 1 | 0 |
| `issue_2293_chart_png_text` | 2 | 0 |
| `issue_7820_sixel_contract` | 7 | 0 |
| `issue_8150_kitty_contract` | 8 | 0 |
| `issue_4961_font_decision_trace` | 12 | 0 |
| `issue_7902_original_frame_and_content` | 7 | 0 |
| `issue_8160_hwp2022_paragraph_relations` | 4 | 0 |
| `native_fractional_glyph_origin` | 9 | 0 |
| `skia_native_glyph_replay` | 26 | 0 |
| `issue_8153_opaque_mixed_axis_image_sampling` | 2 | 0 |
| `issue_8153_print_glyph_geometry` | 9 | 0 |
| `issue_8153_symbol_fallback` | 2 | 0 |
| `issue_536_native_region_cache` | 48 | 0 |
| `skia_region_plan` | 10 | 0 |
| `skia_host_surface` | 13 | 0 |
