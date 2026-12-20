# #10231 렌더·편집 계측 결과

[수행 계획](../plans/task_m100_10231.md) · [구현 계획과 입력 해시](../plans/task_m100_10231_impl.md) · [CLI 사용법](../manual/cli_commands.md)

## 무엇을 비교할 수 있는가

기본 표와 TSV는 기존 네 구간을 유지한다. `bench --json`은 여섯 구간과 회차별 작업량을 더 보여 준다.
동일 입력에서 캐시를 만들 때와 재사용할 때 실제로 몇 번 복사·생성하는지 검사할 수 있다.
Native worker에서는 성공한 열기 요청의 단계와 같은 타일을 다시 그릴 때의 추가 재생 횟수를 구별할 수 있다.
CI 설정, 문서 형식, 조판 규칙과 그리기 정책은 변경하지 않았다.

공개 입력은 KMCC(회의 결과 HWPX), NIFS(수산 기후), 남부(프로그램 양식), 서부(위임전결 규정) 순이다.
기준은 `affde1d04fe65724f6ed8e524e2b35a7ffffd3b6`, 측정 코드는 `cf2ee49cf5914638bb2c54085deb11086b01a2a9`다.
같은 Linux x86_64 호스트에서 Rust 1.93.1, 잠금 파일, release, native-skia와 같은 글꼴 환경을 사용했다.
호스트를 다른 빌드와 공유했으므로 절대 시간이나 한 번의 전후 차이로 개선 여부를 판정하지 않는다.

## 공개 입력 기준선

각 구간의 단위는 ms다. 기존 방식대로 문서를 한 번 열고 5회 측정했다.
추가 여섯 구간은 전체 순서를 한 번 더 실행해 워밍업한 뒤 5회 측정했다.
한 쪽씩 측정한 구간은 회차마다 합산하고 다섯 합의 중앙값을 냈다.
본문 편집은 매번 새 문서의 같은 위치에 ‘가’를 삽입했다.

| 입력 | 파싱 | 조판 추정 | SVG | HWPX | 레이어 생성 | 트리 JSON | Skia 래스터 | Direct PDF | 삽입 | hit-test |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| KMCC | 4.47 | 5.23 | 16.22 | 6.36 | 7.94 | 9.63 | 147.83 | 257.85 | 2.24 | 3.95 |
| NIFS | 2.31 | 8.67 | 54.88 | 15.43 | 26.80 | 27.73 | 166.38 | 321.02 | 1.31 | 5.18 |
| 남부 | 3.48 | 10.92 | 52.38 | 10.63 | 33.03 | 42.57 | 303.02 | 475.74 | 2.20 | 10.24 |
| 서부 | 2.09 | 11.39 | 35.63 | 9.90 | 18.23 | 19.26 | 148.32 | 141.07 | 4.13 | 0.81 |

네 문서 모두 회차별 작업량이 일정했다. 화면과 인쇄에서 각각 쪽 수만큼 레이어 트리를 만들었다.
한 글자 삽입으로 다시 조판한 문단은 차례로 32·22·68·183개였다. 해당 편집은 코어 본문 삽입을 직접 호출해 이력 스냅샷이 0개다.

[JSON 원본](task_m100_10231/bench.json)에는 각 회차의 작업량과 본문 위치가 들어 있다.
기본 명령의 [기준 TSV](task_m100_10231/base/bench.tsv)와 [후보 TSV](task_m100_10231/head/bench.tsv)는
JSON 측정과 별도로 실행했다. 조판은 `max(0, median(load) − median(parse))`로 추정하고 기존 네 구간만 합산했다.
추가 여섯 구간은 기준판에서 미측정이다.

기본 명령 첫 비교에서 KMCC 합계가 32.46 → 50.07ms로 달라져 [8쌍을 추가로 측정](task_m100_10231/pairs.tsv)했다.
홀수 쌍은 기준판, 짝수 쌍은 후보판을 먼저 실행했다. 각 실행의 `total_ms`를 버전별로 모아 중앙값을 비교했다.

| 입력 | 기준 합계(ms) | 후보 합계(ms) | 상대 변화 |
|---|---:|---:|---:|
| KMCC | 82.21 | 78.88 | −4.1% |
| NIFS | 165.375 | 170.64 | +3.2% |
| 남부 | 154.095 | 152.35 | −1.1% |
| 서부 | 138.815 | 113.715 | −18.1% |

KMCC는 기준판만 보아도 48.70~96.99ms였다. 작업량이 같아도 이 환경에서 시간 측정은 편차가 크다.

### 재현

```bash
cargo build --locked --release --features native-skia --bin rhwp -p rhwp
bin="${CARGO_TARGET_DIR:-target}/release/rhwp"
inputs=(samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx
        samples/hwp/korean-public-institutions/{nifs-fisheries-climate-2024,seoul-south-program-form-2026,seoul-west-delegation-rules-2023}-script-free.hwp)
"$bin" bench "${inputs[@]}" -n 5 --tsv output/bench.tsv
"$bin" bench "${inputs[@]}" --json -n 5 > output/bench.json
python3 -B gym/tools/competitive_bench.py --limit 1 --timeout 120 --out-json output/competitive.json --out-md output/competitive.md
```

## 작업량과 Native 열기

- [트리·편집 검사](../../tests/cases/issue_10231_work_counters.rs)는 첫 생성과 캐시 재조회, 빌림과 복사, 조회와 재조판, 이력 재사용과 잘못된 revision 거절을 대조한다.
  [거대 셀](../../tests/issue_1949_giant_cell_render_perf.rs)은 115쪽을 그릴 때 셀 유닛 문단 2,507~2,773개를 요구한다.
  개발 빌드 실측은 2,619개다. 경과 시간 상한을 두지 않는다.
- [열기·셀 입력 검증](../working/task_m100_10231_stage4.md)의 표 HWPX는 한 번의 개발 빌드 관측에서 파싱 95,357, 스타일 2,188,
  재구성 1,751, 페이지네이션 60,130, 글꼴 준비 1,568µs였다. 외부 왕복 297.50ms에는 큐와 그 외 초기화가 포함된다.
  같은 타일을 다시 요청했을 때 추가 재생은 0회였다. 검색·hit-test·복구 자동 저장은 요청 왕복으로 측정했다.
- [이력 해제 실험](../working/task_m100_10231_stage5.md)에서 한 글자씩 8회 편집 후 이력을 비웠을 때
  Rust 할당 요청의 순감소량은 작은 본문 HWP 721,560바이트, KMCC 1,903,276바이트였다.
  이력을 다시 비우면 두 입력 모두 0이었다. 유지된 컨테이너 용량, C++ 할당과 RSS는 미측정이다.

```bash
cargo build --locked --lib -p rhwp --features native-skia
debug="${CARGO_TARGET_DIR:-target}/debug"
link=()
for d in "$debug"/build/skia-bindings-*/out/skia; do link+=(-L "native=$d"); done
rustc --edition 2021 mydocs/report/task_m100_10231/undo_heap.rs \
  --extern rhwp="$debug/deps/librhwp.rlib" -L dependency="$debug/deps" "${link[@]}" -o output/undo_heap
output/undo_heap samples/para-001.hwp
output/undo_heap samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx 5
```

## 출력 보존

기준판과 후보판의 Native CLI PNG 15쪽, 레이어 SVG 15쪽, Direct PDF 4건의 추출 텍스트가 바이트 단위로 일치했다.
Visual Sweep에서도 Native 15쪽과 새 WASM 15쪽이 각각 기준판의 PNG와 동일했다.
[비교한 64개 산출물의 SHA-256](task_m100_10231/sha256.tsv)을 남겼다. PDF는 추출 텍스트를 대조했다.

| 입력 | 쪽 | Native 전후 최저(%) | WASM 전후 최저(%) |
|---|---:|---:|---:|
| KMCC | 2 | 99.04 | 99.59 |
| NIFS | 4 | 98.90 | 99.82 |
| 남부 | 3 | 99.97 | 99.94 |
| 서부 | 6 | 97.06 | 97.17 |

[기준](task_m100_10231/base/)과 [후보](task_m100_10231/head/)의 백엔드별 TSV 원본이 일치했다.
표는 같은 입력의 한컴 2020 인쇄본(11.0.0.9172)과 비교한 전쪽 raw 실루엣 일치율의 최솟값이다.
96 DPI, 공차 2px, compat 2022를 사용했고 네 문서 모두 인쇄본과 쪽 수가 같았다.
웹 패키지는 `wasm-pack` 0.14.0, `wasm-bindgen` 0.2.127과 `wasm-opt` 134로 빌드했다.
브라우저에서 실제로 읽은 WASM의 SHA-256을 빌드 기록과 대조했다.
Native 기준판은 별도로 보존한 실행 파일을 후보의 검증 스크립트에서 지정했다.

| 산출물 | 기준 SHA-256 | 후보 SHA-256 |
|---|---|---|
| Native CLI | `12e5ae4a374024f4cfe4b7c4f25d2762fa6dfb256767c0b7e16d01e5ebd92104` | `4c0bb91e40fa443ca429d25387afcdf6d7e7bb44ac9fe81fc8094ce3edbad121` |
| WASM | `2ac2d5939e16cd1ad92e7ce29292f59ad4eb97ff3ae175bbefbdbea9935e665c` | `5eef225bded49e6e5d77c059bc0eec9d2bc576332885c5a69f0c972dee113728` |

### 서부 1·2쪽 판독

98% 미만은 두 버전에서 동일했다. [Native 1쪽](task_m100_10231/head/native/west-review_001.png) 97.20%,
[Native 2쪽](task_m100_10231/head/native/west-review_002.png) 97.06%,
[WASM 1쪽](task_m100_10231/head/wasm/west-review_001.png) 97.17%다.

- PDF의 글꼴 목록과 문서 선언을 대조했다. 시스템 글꼴과 자동 웹폰트 공급을 시도했다.
  로컬 후보 318개 파일(347개 face) 중 LexiGulim은 있었지만 같은 HY헤드라인M, 굴림, 휴먼명조와 HCI Poppy는 없었다.
  PDF의 부분 임베딩으로는 문서 전체에 쓸 원본 폰트를 공급할 수 없다.
- Native의 웹폰트 매핑에는 HY헤드라인M → NotoSansKRThin-Bold, 굴림 → NotoSansKRExtraLight,
  휴먼명조 → NotoSansKR-Regular, HCI Poppy → NotoSerifKRExtraLight-Regular가 기록됐다.
  별도 로컬 대체 기록은 비어 있었다. WASM은 `RHWP_REVIEW_FONT_GLYPH=서`로 1쪽을 다시 그렸다.
  HY헤드라인M을 요청한 두 크기의 CSS와 같은 스타일에서 Chromium이 선택한 face는 NotoSansCJKkr-Bold였다.
- [Native 1쪽](task_m100_10231/head/native/west-overlay_001.png)과 [WASM 1쪽](task_m100_10231/head/wasm/west-overlay_001.png)의
  공차 밖 실루엣 차이 각각 1,859개, 1,879개는 모두 제목·부제·날짜·기관명에 있었다.
  두 띠와 로고 외곽의 공차 밖 차이는 0개였다. 로고는 인쇄본보다 색이 진했다.
  [Native 2쪽](task_m100_10231/head/native/west-overlay_002.png)은 공차 밖 642개 중 426개가 서명행에 모였다.
  줄바꿈과 쪽 번호는 일치했다. 이 결과는 같은 조건의 기준판에도 나타났다.

### 출력 비교 재현

각 버전의 저장소 루트에서 위의 `bin`과 `inputs`를 사용한다. Chromium은 `VISUAL_SWEEP_CHROME`에 지정한다.
`output`은 두 버전의 결과가 섞이지 않도록 서로 다른 작업 트리에 둔다.

```bash
python3 scripts/measure_render_diff_wasm.py --profile release --build-mode standard --package-dir "$PWD/pkg" --output output/wasm-build
targets=()
for f in "${inputs[@]}"; do
  ext=${f##*.}
  stem=${f##*/}
  stem=${stem%.*}
  pdf="pdf/$ext/korean-public-institutions/$stem-$ext-2020.pdf"
  targets+=(--file-target "$stem" "$f" "$pdf")
  d="output/$stem"
  mkdir -p "$d"/{png,svg}
  opts=(--profile print --compat 2022 --json)
  "$bin" export-png "$f" "${opts[@]}" --dpi 96 --scale 1 -o "$d/png"
  "$bin" export-svg "$f" "${opts[@]}" --backend layer -o "$d/svg"
  "$bin" export-pdf "$f" "${opts[@]}" --backend direct -o "$d/direct.pdf"
  pdftotext -enc UTF-8 -layout "$d/direct.pdf" "$d/direct.txt"
  (cd "$d" && sha256sum png/*.png svg/*.svg direct.txt > sha256.manifest)
done
sweep=(scripts/visual_sweep.py --rasterizer png --rhwp-bin "$bin" --dpi 96 --compat 2022 --page-workers 1)
python3 "${sweep[@]}" --silhouette-only "${targets[@]}" --out output/native
export RHWP_WASM_BUILD_MANIFEST="$PWD/output/wasm-build/build.json"
python3 "${sweep[@]}" --silhouette-only "${targets[@]}" --wasm-pkg "$PWD/pkg" --out output/wasm
for p in 1 2; do
  RHWP_REVIEW_FONT_GLYPH=서 python3 "${sweep[@]}" --file-target "$stem" "$f" "$pdf" --page "$p" --out "output/native-$p"
done
RHWP_REVIEW_FONT_GLYPH=서 python3 "${sweep[@]}" --file-target "$stem" "$f" "$pdf" --page 1 --wasm-pkg "$PWD/pkg" --out output/wasm-1
```

## 범위와 재현 중 확인한 제약

- `bench samples/hml/exambank_math_equations_min.hwpx --json -n 1`은 캐럿 조회의 `InvalidCoreResult`로 종료 코드 1과
  표준 출력 0바이트를 반환한다. [별도 확인](../working/task_m100_10231_stage2.md)에서 시작 캐럿 높이가 0인 문단을 확인했다.
  실제 조회 실패를 미측정 성공으로 바꾸지 않았다. 이 문서는 네 건의 성공 표에 포함하지 않았다.
- M6은 기존 Studio 측정에서 호출별 관측값을 확인해 계측을 추가하지 않았다.
  Node 24.22.1과 Chromium에서 `?renderer=canvas2d&scrollProbe=1&scrollProbeBudget=1`로
  `samples/hwpspec.hwp` 178쪽을 열고 스크롤 측정 20회를 완료했다. 오류는 없었다.
  `wasm.pageInfo` 83회, `wasm.overlayImages` 6회, `wasm.layerRaster` 3회가 기록됐다.
  각 포괄 시간은 6.9, 31.3, 218.4ms이며 중첩 가능한 구간을 더하지 않는다.
- 보조 E2E의 거대 셀 HWP 영문 입력은 양쪽 모두 통과했다. 후보에서 3회 모두 부분 갱신했고 전체 쪽 렌더와
  `flush`는 0회였다. **한글 조합 검사는 두 빌드에서 모두 실패했다.** 두 추적 모두 문자 위치 131·132·133에서
  `wasm.getCursorRectInCell`을 3회씩 호출했다. [중복 조회 검사](../../rhwp-studio/e2e/probe-input-perf-issue3137.mjs#L1182)는
  0회를 요구한다. 두 커밋의 Studio 트리 해시는 `c946e52c3dae4f29a8d568399836f6b4a92327f9`로 같다.
  조합 표시 경로와 검사 기준은 이 변경 범위에서 제외했다.

```bash
cd rhwp-studio
npm ci --ignore-scripts --no-audit --no-fund --prefer-offline
# 표준 release 패키지로 Vite를 127.0.0.1의 17700 포트에서 실행하고 별도 터미널에서 측정한다.
export VITE_URL=http://127.0.0.1:17700 ISSUE3743_CAPTURE_PRECONTRACT=1
for kind in english ime; do
  npm run e2e:issue-3137-perf -- --formats=hwp --kinds="$kind" --cadences=0 \
    --iterations=3 --warmups=1 --output="../output/3137-$kind"
done
```
