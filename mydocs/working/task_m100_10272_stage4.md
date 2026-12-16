# #10272 4단계 · 한 줄 본문과 셀의 편집 범위

기존 짧은 본문 입력 외에 긴 삽입과 단순 표 셀의 같은 문단 편집을 검사한다.
줄 수, 문단 위치, 표의 행 높이와 쪽 배치가 유지될 때 해당 쪽만 갱신한다.
중첩 셀과 여러 문단이 있는 셀의 배치가 한 쪽에 한정된다고 보지 않는다.
이 경우에도 3단계의 조합 이력은 사용할 수 있다.

## 대조 실험

`issue_10272_local_text`의 두 입력은 각각 3쪽 본문과 한 칸 표로 만들었다.
선행판에 같은 검사를 연결하면 한 줄에 들어가는 경우에도 6개와 2개를 다시
조판해 실패했다. 아래는 변경판의 일반 코어 편집과 네이티브 편집에서
`WorkCounters.typeset_paragraphs`로 센 본문 문단 수다.

| 삽입 조건 | 일반 코어 | 편집기 |
| --- | ---: | ---: |
| 본문 123456789한 | 6 | 0 |
| 본문 한 120자 | 6 | 6 |
| 한 칸 표 한 글자 | 2 | 0 |
| 한 칸 표 한 120자 | 2 | 2 |

네 경우 모두 쪽 수, 전쪽 SVG, 캐럿, 선택 사각형, HWP와 HWPX 저장 바이트를
대조했다. 1단계의 빌드 방식으로 새 로컬 입력 검사 2개와 이력 검사 9개,
기존 네이티브 편집기 36개 및 IME 22개를 통과했다.

## 독립 인쇄본과 편집 결과 대조

[리뷰 요청](https://github.com/seo-rii/rhwp/pull/90#discussion_r4907058078)에 따라
`9a1c1577b9e95c514d41a37f2a26d4e853c9e099`의 편집 결과를 입력으로 사용했다.
기존 두 경로의 비교는 캐럿과 선택 영역, 메모리 안의 페이지 배치가 같은지 확인한다.
독립 비교는 그 편집을 **저장한 HWPX를 다시 열어** 인쇄했을 때의 본문·셀 배치와
줄바꿈, 쪽 수를 확인한다. 인쇄본에는 편집기의 캐럿과 선택 표시가 없다.

### 입력 추출

`tests/cases/issue_10272_local_text.rs`의 복사본에서 `compare_insert`의 마지막
HWPX 바이트 비교 직후에 아래 코드를 넣었다. `pages` 모듈의 `include!`는 원래의
`tests/support/raster_page_core.rs`를 가리키게 했다. 테스트와 동일한 순서로
두 번 실행해 네 파일이 각각 바이트 단위로 같은지 확인했다. 검증 원본의 SHA-256은
[입력과 증거의 해시](../report/task_m100_10272/SHA256SUMS)에 있다.

```rust
let case = match (range.focus.cell_path.is_empty(), local) {
    (true, true) => "body-short",
    (true, false) => "body-wrap",
    (false, true) => "cell-short",
    (false, false) => "cell-wrap",
};
let path = std::path::PathBuf::from(std::env::var_os("FIXTURES").unwrap());
std::fs::write(path.join(format!("{case}.hwpx")), edited.export_hwpx_native().unwrap()).unwrap();
```

첫 HWP 시도의 영수증은 `input_preprocess`가 `scripts_disabled`여서 사용하지 않았다.
네 HWPX는 모두 스크립트 항목이 없고 실제 인쇄 영수증에 `none`이 찍혔다.
`tools/refresh_oracle_pdfs.py`의 `convert_one`과 저장소의 MCP 클라이언트 0.10.0으로
한컴 2020(11.0.0.9172)에서 Hancom PDF 프린터로 인쇄했다.
네 건 모두 `hancom2020_pdf_driver_one_up`, method 0이다.
[인쇄 영수증](../report/task_m100_10272/receipts/)마다
`tools/oracle_public/audit_print_pairs.py`의 `audit`에서 입력과 출력의 해시,
job ID, 제품과 인쇄 방법을 확인했다.

### 전쪽 측정 재현

Linux x86_64와 Rust 1.93.1에서 동일 소스로 Native Skia와 WASM을 각각
release로 새로 빌드했다. 기본 작업공간에서 아래 명령으로 재현할 수 있다. WASM은 Chromium에서 실행했다.
[시각 비교 가이드](../manual/verification/visual_sweep_guide.md)에 따라
96 DPI, PDFium, Print, 호환 세대 2022, 허용 거리 2픽셀의 색상 경계 보정 전
`silhouette_raw_match_percent`를 사용했다. 비교 영역은 제외하지 않았다.
각 문서의 첫 쪽부터 마지막 쪽까지 검사했다.

```bash
set -euo pipefail
run=$(mktemp -d)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/pr-review}"
cargo build --locked --release -p rhwp --features native-skia --bin rhwp
python3 scripts/measure_render_diff_wasm.py --profile release --build-mode standard \
  --package-dir "$PWD/pkg" --output "$run/wasm-qa"
targets=()
for stem in body-short body-wrap cell-short cell-wrap; do
  base="tests/fixtures/issue10272/$stem"
  targets+=(--file-target "$stem" "$base.hwpx" "$base-hwpx-2020.pdf")
done
for mode in native wasm; do
  opts=()
  if [[ "$mode" == wasm ]]; then
    export RHWP_WASM_BUILD_MANIFEST="$run/wasm-qa/build.json"
    opts=(--wasm-pkg "$PWD/pkg")
  fi
  sweep=(python3 scripts/visual_sweep.py --rasterizer png --rhwp-bin "$CARGO_TARGET_DIR/release/rhwp"
         --dpi 96 --compat 2022 --page-workers 1 "${targets[@]}" "${opts[@]}")
  "${sweep[@]}" --silhouette-only --out "$run/sweep-$mode"
  "${sweep[@]}" --out "$run/review-$mode"
done
```

### 문서별 결과

| 편집 결과 | 비교한 쪽 | Native 최저 | fresh WASM 최저 | 전쪽 TSV와 대표 PNG |
| --- | --- | ---: | ---: | --- |
| [본문 10자](../../tests/fixtures/issue10272/body-short.hwpx) | 1–3쪽 | 100.00% | 100.00% | [body-short](../report/task_m100_10272/body-short/) |
| [본문 120자](../../tests/fixtures/issue10272/body-wrap.hwpx) | 1–3쪽 | 100.00% | 100.00% | [body-wrap](../report/task_m100_10272/body-wrap/) |
| [셀 한 글자](../../tests/fixtures/issue10272/cell-short.hwpx) | 1쪽 | 100.00% | 100.00% | [cell-short](../report/task_m100_10272/cell-short/) |
| [셀 120자](../../tests/fixtures/issue10272/cell-wrap.hwpx) | 1쪽 | 100.00% | 100.00% | [cell-wrap](../report/task_m100_10272/cell-wrap/) |

2026-12-14에 [한컴 인쇄본 4개](../../tests/fixtures/issue10272/)의 8쪽을
각 경로에서 모두 비교했다. 각 폴더의 `native/`와 `wasm/`에 전쪽
`silhouette.tsv`, `silhouette_manifest.json`과 편집한 쪽의 `review_*.png`가 있다.
TSV는 원본 그대로이며 manifest의 `tsv_sha256`과 대조했다. manifest에서 저장소
경로는 상대 경로로, 로컬 측정 폴더와 임시 경로는 `$RUN`, `$TMP`, `$HOME`으로
표기했다. 각 manifest의 `provenance`에서 공급 글꼴과 실행물의 해시를 확인할 수 있다.

실루엣 전용 모드의 자동 판정은 `not_evaluated`다. 일반 모드로 다시 그린
양쪽 PNG의 해시가 전용 모드의 해당 쪽과 일치했다. 일반 모드의
[쪽별 지표](../report/task_m100_10272/pages.tsv)에서 네 문서 모두 두 경로의
`pr_review_gate`가 `passed`였고 검사 후보와 누락 쪽은 각각 0개다.
전체 쪽의 픽셀 일치율 최저는 Native 98.95596%, WASM 98.69229%였다.

Codex가 본문 2쪽과 표 1쪽의 짧은 입력 및 120자 입력을 양쪽 경로에서 확인했다.
대표 PNG 8장의 왼쪽은 rhwp, 가운데는 인쇄본, 오른쪽은 겹친 결과다.
두 짧은 입력은 한 줄이고 120자 삽입은 모두 세 줄이다. 줄 끝의 ‘나다’가 남고
셀의 아래 선은 마지막 줄을 감싼다. 겹친 그림에서는 획 가장자리와 셀 테두리의
농도 차이가 보인다. 특히 짧은 셀은 `visual_accuracy_proxy_percent`가
Native 5.04854%, WASM 4.32934%다. 100.00%는 허용 거리 안의 내용 실루엣에
한정되며 글자와 테두리의 픽셀 차이가 남아 있다.
