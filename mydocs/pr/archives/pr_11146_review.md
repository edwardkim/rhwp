# PR #11146 검토 — 중첩 표의 행 경계에서 나뉜 칸의 가운데 정렬

## 최종 판정

**메인터너 보정 후 수용 가능 — #11136 해결 범위의 로컬 검증 완료.**
원 PR로 1·2쪽의 표가 가운데 정렬되고 23행이 한 번씩 이어졌다. 메인터너가 별도로 CanvasKit에서 빠지던 사각 숫자 18을 복구했다. 통합 PR은 최신 head의 CI와 병합 가능 여부를 다시 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| 원 PR·작성자 | [#11146](https://github.com/edwardkim/rhwp/pull/11146) · planet6897 · 대상 devel. [#11117](https://github.com/edwardkim/rhwp/pull/11117) 기여 이력이 있다. |
| 원 변경 | `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe` → `60e168272db4120e330c7f847ad3e47a6ff4fdbc`, 커밋 1개, 파일 20개, +214/−9 |
| 접수 상태 | 일반 PR, MERGEABLE. 리뷰어 미지정에서 jangster77 지정. [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52517956091)에서 Lint, Native Skia, Build & Test 성공. |
| 통합 적용 | 기준 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`, 체리픽 `7f5733bd4d931564ec60ea7857ce62196c42d9e3` |
| 관련 이슈 | [#11136](https://github.com/edwardkim/rhwp/issues/11136) 종료 대상 |
| Native·WASM 검증 코드 | `f03abe846985e78789bd5e01d53982329dcc611f` |
| Studio 검증 코드 | `4af8a0df90260a15c25c540b05547f610227ecac` |

## 변경과 검토 범위

[대변인 정례 브리핑 제175호](../../../samples/issue11136/weekly_plan.hwp)는 가운데 정렬된 한 칸에
23행짜리 표가 들어 있다. 쪽 경계가 표의 8번과 9번 항목 사이에 오면 기존 코드는 가운데 정렬을 건너뛰었다.
원 PR은 한 칸짜리 바깥 표의 조각이 안쪽 표의 온전한 행에서 나뉠 때, 남는 높이를 위아래에 반씩 배분한다.
내용과 상자 높이의 차이로 계산한 이동량은 1쪽 8.37px, 2쪽 11.61px다.
[회귀](../../../tests/cases/issue_11136_pinned_cell_nested_row_center.rs)는 위아래 여백, 23행의 누락·중복과
위 정렬 대조군을 구분한다. 행 중간에서 잘리거나 가운데 정렬이 아닌 칸은 적용 대상에서 제외한다.

## 원본과 인쇄용 사본

기여자는 원본의 링크에 있는 짝이 없는 닫는 괄호로 인해 한컴 PDF의 문법 검사가 실패해
[인쇄용 사본](../assets/issue_11136/weekly_plan-print-input.hwp)에서 링크 주소만 바꿨다고 밝혔다.
[기준 PDF](../../../pdf/issue11136/weekly_plan-2020.pdf)의 `pdfinfo`는 Hwp 2020 11.0.0.9172,
Hancom PDF 1.3.0.550, 9쪽이다. 검토에는 원본 HWP를 사용했다.

메인터너의 `export-svg --compat 2022 --profile print` 대조에서 원본과 사본의 SVG는 9쪽 중 8쪽이
바이트까지 같았다. 7쪽은 투명한 클릭 영역 두 곳의 `href`에 각각 `www.safetykorea.kr)%EC%97%90`와
`www.safetykorea.kr/a`가 남았다. 해당 두 주소를 제외하면 나머지 바이트가 같고, `rsvg-convert`로 그린
9쪽 전체 RGBA 값도 일치했다. 주소는 다르지만 두 파일의 인쇄 위치를 비교할 수 있음을 확인했다.

[원문과 인쇄용 사본의 경로별 대조](../assets/integration_11130_11146_20261229/11146/print-input.tsv)에서 Node WASM SVG도
같은 두 주소를 제외하면 바이트가 같았다. [별도 대조 문서](../../../samples/basic/issue2007_nested_cell_pagination_42065.hwp)는
기준판과 통합 후보의 [17쪽 전부](../assets/integration_11130_11146_20261229/11146/control.tsv)가 Native와 WASM 각각에서 SVG까지 같았다.

[조각별 렌더 트리](../assets/integration_11130_11146_20261229/11146/fragments.tsv)에서 1쪽은 `row 0~8`, 2쪽은 `row 9~22`다.
따라서 코드의 `row 8/9` 경계는 머리행을 포함해 위에서 센 **9번째와 10번째 행 사이**다.
표에 인쇄된 번호로는 8번과 9번 사이에 해당한다. 1쪽 9행과 2쪽 14행을 합치면 23행이다.
Native와 WASM 모두 기준판(`base`) → 원 PR(`11146`) → 통합 후보(`c5`)에서 바깥 표의 위치·높이와
안쪽 표의 조각 높이가 유지됐다. 렌더 트리가 소수 첫째 자리로 반올림한 안쪽 표 시작 y는
1쪽 747.5 → 755.8 → 755.8px, 2쪽 120.9 → 132.5 → 132.5px였다.

## 검증 입력과 결과

[파일별 입력](../assets/integration_11130_11146_20261229/11146/inputs.tsv) 및 [글꼴·출력 조건](../assets/integration_11130_11146_20261229/inputs.json)에서 원 head와 통합 후보의 문서·PDF·제출 TSV를 바이트 단위로 대조했다.
입력은 모두 두 커밋에 들어 있고 파일별 SHA-256이 일치했다. 기준은 기여자가 제출한 데스크톱 한글 2020
(`Hwp 2020 11.0.0.9172`, `Hancom PDF 1.3.0.550`) 인쇄본이다.
고정한 devel, 독립 빌드한 원 head, 통합 후보에 같은 입력·인쇄본과 글꼴을 공급했다.
`scripts/visual_sweep.py`로 96 DPI, 인쇄 프로필, `--compat 2022`에서
Native Skia와 새로 빌드한 WASM Canvas2D를 각각 전쪽 대조했다.
WASM은 macOS에서 `scripts/wasm-pack-locked.sh --target web --out-dir <pkg> --no-opt`로 빌드했다.

원 PR은 인쇄용 사본에 MCP 한글 2020 Print를 사용했다고 기록했다. 동일한 글꼴 파일 30개를 `--font-path`로 지정하고 `--embed-fonts=full`로 공급했다.
[전쪽 대조](../assets/integration_11130_11146_20261229/claims.tsv) 중 이 PR의 18건에서 누락, 98% 미만, 기준판 대비 하락은 각각 0건이다.
동일 환경의 원 head와 통합 후보에서 PNG 18쌍이 바이트까지 같았다.
아래 raw 실루엣은 기준판에서 통합 후보로의 변화다.

| 출력 | 1쪽 | 2쪽 | 통합 후보 전쪽 최저 | 원 PR 제출 TSV |
| --- | ---: | ---: | ---: | --- |
| Native | 70.05 → 99.92% | 51.10 → 99.97% | 3쪽 99.71% | [전쪽 최저 99.81%](../assets/issue_11136/native/weekly_plan_silhouette.tsv) |
| fresh WASM | 70.29 → 99.81% | 51.10 → 99.93% | 3쪽 99.67% | [전쪽 최저 99.66%](../assets/issue_11136/wasm/weekly_plan_silhouette.tsv) |

3~9쪽 두 경로의 값은 같은 환경의 기준판과 같았다. 아래는 기여자가 제출한 TSV보다 낮았던 쪽이다.
각 수치는 제출 → 같은 환경에서 재측정한 원 head 및 통합 후보 순이다.

- Native 1쪽 99.95 → 99.92%, 3쪽 99.81 → 99.71%, 4쪽 99.90 → 99.85%, 5쪽 99.81 → 99.80%,
  6쪽 99.94 → 99.91%, 7쪽 99.88 → 99.81%, 8쪽 99.96 → 99.93%, 9쪽 99.97 → 99.94%.
- fresh WASM 1쪽 99.95 → 99.81%, 2쪽 99.94 → 99.93%, 4쪽 99.81 → 99.72%, 5쪽 99.81 → 99.68%,
  6쪽 99.93 → 99.85%, 7쪽 99.90 → 99.68%, 8쪽 99.99 → 99.93%, 9쪽 100.00 → 99.94%.

원 head를 독립 빌드해 같은 조건에서 측정하자 제출 당시와의 차이가 원 head에서도 나타났다. 통합으로 인한 하락은 없었다.
제출 환경의 개별 글꼴이나 버전이 차이에 기여한 정도는 특정하지 않았다.

### 기본 글꼴로 내보낸 SVG

[원 head와 후보의 SVG](../assets/integration_11130_11146_20261229/11146/head-svg.tsv)는 위의 명시적 글꼴 공급과 구분한다.
오프라인 Native CLI에서 글꼴 인자를 빼고 원문을 내보내면 2~7쪽의 `일시․장소` 등에서
한점 리더(U+2024) 15개를 그리는 방식이 다르다. 원 PR의 기반에는 없고 최신 devel에 들어간
[선행 변경](https://github.com/edwardkim/rhwp/commit/b78af57713de426435b7f939435432655a3c060e)에서 글꼴의 실제 기호 지원 여부와
전각 폭을 구분한다. 후보는 해당 점에 타원을 그리고 검색용 글자를 투명하게 둔다.
두 SVG를 흰 바탕 794×1122px로 렌더링해 비교한 결과, 달라진 258픽셀은 모두 해당 기호 중심에서
가로·세로로 각각 8px 이내에 있었다. 이 차이는 표의 상하 위치나 7쪽 링크 주소와 별개다.
Node WASM의 원 head와 후보는 2~6쪽의 SVG 변환·클립 표기가 달랐지만 두 판 모두 점을 타원으로
표현했다. `rsvg-convert`로 흰 바탕에 그린 9쪽 모두 원 head와 후보, 인쇄용 사본의 픽셀이 같았다.
이 SVG 검사는 실제 WASM Canvas2D 출력과 별도로 진행했다.

같은 Native 빌드의 `librhwp.rlib`를 `rustc --test --extern rhwp=<rlib>`로 연결했다.
`issue_11136_pinned_cell_nested_row_center`의 가운데 정렬, 위 정렬, 23행 보존 검사 3건이 통과했다.

### Studio에서 사용한 렌더러

원 PR로 1·2쪽의 표 위치와 여백은 바로잡혔지만 2쪽 산업 항목의 **사각형 안 숫자 18**을 Studio에서 확인하다
기존 결함을 발견했다. 기준판과 보정 직전 후보(`d58d8fc009`)는 Canvas2D에서만 18을 그렸다.
CanvasKit 기본과 호환은 사설 영역 두 글자를 그대로 그리려 해 `textRun:glyphMapping`을 기록했고 숫자가 빠졌다.

메인터너는 [인쇄용 사본 설명을 바로잡은 커밋](https://github.com/edwardkim/rhwp/commit/5b6ce04b64a848f4be239ea7554106602bf1650f)과 별도로
[CanvasKit 재생 코드](https://github.com/edwardkim/rhwp/commit/2815038c8302f266eaa40b3f411672600b4f47d8)를 보정했다.
[원인 분석과 재현](../../tech/investigations/integration_11130_11146_20261229/11146.md)대로 글자 겹치기에서
U+F02BA와 U+F02CB를 숫자 18로 조합한다. 명시된 테두리가 없을 때에만 첫 글자의 블록에서 사각형을 얻는다.
원 PR의 조판과 문서 저장, 일반 텍스트 및 글꼴 선택은 건드리지 않았다.

[Studio 기록](../assets/integration_11130_11146_20261229/studio.json)에서 1·2쪽에 요청한 Canvas2D·CanvasKit 기본·CanvasKit 호환 6건이
글꼴 누락이나 폴백 없이 각 경로로 출력됐다. 두 CanvasKit 모드 모두 18이 사각형 안에 표시되고
`textRun:glyphMapping`이 사라졌다. 보정 직전 후보와 비교해 1쪽 세 화면과 2쪽 Canvas2D는 바이트가 같았다.
두 CanvasKit 모드가 출력한 2쪽 PNG는 SHA-256
`684319ae2c17a5c01a4d1896264add0f7288db25071cd8714c5ddb5697b7b8fe`로 같았다.
[보정 전](../assets/integration_11130_11146_20261229/weekly-plan-studio/before.png)과 [보정 후](../assets/integration_11130_11146_20261229/weekly-plan-studio/after.png)의 [화면 검사표](../assets/integration_11130_11146_20261229/weekly-plan-studio/screens.tsv)에서 `2815038c83` 보정으로 달라진 425픽셀은 모두 사각 숫자 표지의 22×22px 안에 있다. 이 영역은 두 화면의
변경 픽셀을 확인한 결과이며, 회귀 검사에서는 픽셀 좌표를 고정하지 않는다. Canvas2D와 CanvasKit 사이의
획 두께 차이는 남아 있다.

Headless Chrome 160.0.8195.19에서 로컬 글꼴을 허용하고 CanvasKit 소프트웨어 표면을 사용했다.
Studio와 Visual Sweep은 같은 WASM 모듈(`535e74b51817385b1814c395e3f18076101961e877d090e41bc30fa494b5bc99`)을 읽었다.
화면 검사는 인쇄 프로필의 실루엣 수치와 분리했다.

### 공통 검사

전체 회귀와 lint 결과는 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md), 보호문서 결과는 [전쪽 대조](../assets/integration_11130_11146_20261229/protected.tsv)에 기록한다.
Studio는 `node e2e/renderer-contract.test.mjs`, `./node_modules/.bin/tsc --noEmit`과 글꼴 범위 검사를 통과했다.
단위 검사 3,126건 중 3,124건이 통과했고 2건을 건너뛰었다.

## 공통 조판 원칙

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR의 head와 CI는 접수 표에서, 통합 후보의 로컬 검사는 [공통 기록](../assets/integration_11130_11146_20261229/README.md), 보호문서 결과는 [전쪽 비교](../assets/integration_11130_11146_20261229/protected.tsv)에 기록했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | #11136의 독립 인쇄 위치와 [기존 행 경계 판정](../../../src/renderer/layout/table_partial.rs)을 함께 대조했다. |
| 구현 근거와 일반성 | 충족 | `closes_whole_nested_row_before`를 양쪽 경계에서 확인한다. 특정 페이지나 표 높이를 조건으로 쓰지 않는다. |
| 측정·배치 일관성 | 충족 | 각 쪽에서 예약한 칸 높이와 그 안에 배치할 내용의 차를 반으로 나눴다. 위아래 여백 차이를 회귀로 확인했다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | 원 PR의 이전 기반에 없던 #11142의 단 전환·기호 처리와 통합 후 중첩 표의 배치를 분리해 검사했다. |
| 최종 출력 소비 계약 | 충족 | Native·WASM의 PNG 및 별도 SVG에서 링크와 기호를 대조했다. Studio에서 CanvasKit 두 모드의 18 표지를 확인했다. |
| 분할·이어받기 계약 | 충족 | 1·2쪽의 기존 분할 위치를 유지한다. 23개 행을 각 한 번만 소비하고 이어지는 주석과 산업 항목을 보존했다. |
| 줄 소속과 점유 높이 | 충족 | 쪽에 포함된 행의 점유 범위로 여백을 계산한다. 행 안에서 나뉜 조각과 위 정렬 칸에 이를 강제하지 않는다. |
| 사례와 증거의 독립성 | 충족 | 한컴 인쇄본, 가운데·위 정렬 등 회귀 3건, 별도 대조 문서 17쪽을 확인했다. |
| 기준값 변경 | 비해당 | 원 PR과 해당 통합 범위에서 기준 PDF 교체나 기존 보호 하한 변경이 없다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 제출 전쪽 TSV와 같은 입력의 양쪽 98% 이상 결과를 확인했다. 행·여백·글줄의 상대 위치를 검사한다. |
| 90% 통과 후 확대 판독 | 충족 | 변경 쪽과 최저 쪽에서 글줄·기호·괘선·여백을 독립 인쇄본과 대조했다. 수식 조판은 변경하지 않았다. |
| 주장과 검증 범위 | 충족 | PR #11146의 전쪽 실측과 추가 대조군을 구분했다. 기여자가 수행한 별도 대규모 비교를 통합본의 검사 수에 합치지 않았다. |

## 시각 증적과 남은 차이

수치는 raw 실루엣 / 픽셀 일치율 / 시각 정확도 근사값 순이다. 이상 후보 쪽은 두 경로 모두 0쪽이었다.

| 문서 | 쪽 | Native | fresh WASM |
| --- | ---: | --- | --- |
| 정례 브리핑 | 1 | 99.92 / 95.65 / 62.77% [겹침](../assets/integration_11130_11146_20261229/images/native/weekly_plan/overlay_001.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/weekly_plan/review_001.png) | 99.81 / 94.98 / 57.27% [겹침](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/overlay_001.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/review_001.png) |
| 정례 브리핑 | 2 | 99.97 / 96.57 / 59.26% [겹침](../assets/integration_11130_11146_20261229/images/native/weekly_plan/overlay_002.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/weekly_plan/review_002.png) | 99.93 / 96.54 / 59.12% [겹침](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/overlay_002.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/review_002.png) |
| 정례 브리핑 | 3 | 99.71 / 94.69 / 41.02% [겹침](../assets/integration_11130_11146_20261229/images/native/weekly_plan/overlay_003.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/weekly_plan/review_003.png) | 99.67 / 94.72 / 41.96% [겹침](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/overlay_003.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/review_003.png) |
| 정례 브리핑 | 7 | 99.81 / 95.64 / 45.75% [겹침](../assets/integration_11130_11146_20261229/images/native/weekly_plan/overlay_007.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/weekly_plan/review_007.png) | 99.68 / 95.58 / 45.58% [겹침](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/overlay_007.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/weekly_plan/review_007.png) |

1쪽 보도계획 표의 마지막 8번 항목과 2쪽의 첫 9번 항목, 표 아래 별표 설명과 다음 제목이
인쇄본과 같은 순서로 이어졌다. 3쪽의 영문·숫자 획과 날짜 주변, 일부 제목과 표의 점선에서
두께와 농도 차이가 보이지만 조각 전체가 위로 이동하는 현상은 사라졌다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라
원 PR과 #11136에 1·2쪽의 상하 여백, 23행 보존, 인쇄용 사본의 클릭 주소 차이와 CanvasKit 사각 숫자 보정 사유를 존댓말로 남긴다.
[전쪽 대조](../assets/integration_11130_11146_20261229/claims.tsv)와 [대표 쪽 지표](../assets/integration_11130_11146_20261229/panel-metrics.tsv)에서
PR #11146의 출력 경로별 수치, 이상 후보 쪽 수와 직접 판독 결과를 인용한다.
병합 커밋과 CI를 확인한 뒤 [그림 목록](../assets/integration_11130_11146_20261229/panels.tsv)의 `overlay`와 `review`를 본문에 표시한다.

`https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11130_11146_20261229/images/<backend>/<document>/overlay_<NNN>.png`

`--body-file`로 게시하고 API와 GitHub 화면에서 본문과 이미지 표시를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
