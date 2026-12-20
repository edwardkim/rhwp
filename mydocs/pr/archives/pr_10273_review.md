# PR #10273 리뷰 — fix(layout, chart): 음수 오프셋 배너의 본문 점유와 AEO 막대 차트의 값·눈금·레이블 수정

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10273) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `f6145daf555082a6eb70c90fdb53f901ff543657`, 체리픽 순서 1/16, 적용 전 `02fc78475915dff28008a1643b1fe40ef146cc94`, 적용 후 `82ab6fed1b8141eb83c22be9812edaa9e2c84de0`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10273/applied-commits.txt)

## 변경과 검토 범위

자리차지 그림의 음수 세로 오프셋에서 문단 원점 아래의 점유만 반영합니다. AEO 막대의 쉼표 숫자, 값축 단위와 눈금, 점별 레이블과 저장 범례 유무를 파서·SVG 출력에서 함께 확인합니다.

## 검증

검사 항목은 `motie_banner_negative_offset_flow`, `customs_aeo_chart_numlit_display_units`, `customs_aeo_stored_square_tail`입니다.

### 156793345-banner-above-empty-host

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/motie-banner-negative-offset/156793345-banner-above-empty-host.hwpx) · [한컴 Print PDF](../../../pdf/motie-banner-negative-offset/156793345-banner-above-empty-host-2020.pdf)

#### Native

전 4쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10273/motie-empty/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/motie-banner-negative-offset/head/native/345_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/motie-empty/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/motie-empty/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-empty/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-empty/native/overlay-001.png)

#### fresh WASM

전 4쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/motie-banner-negative-offset/head/wasm/345_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/overlay-001.png)

### 156793375-banner-intrudes-anchor

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/motie-banner-negative-offset/156793375-banner-intrudes-anchor.hwpx) · [한컴 Print PDF](../../../pdf/motie-banner-negative-offset/156793375-banner-intrudes-anchor-2020.pdf)

#### Native

전 3쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10273/motie-title/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/motie-banner-negative-offset/head/native/375_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/motie-title/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/motie-title/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-title/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-title/native/overlay-001.png)

#### fresh WASM

전 3쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10273/motie-title/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/motie-banner-negative-offset/head/wasm/375_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/motie-title/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/motie-title/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-title/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-title/wasm/overlay-001.png)

### 156793437-aeo-formatted-numlit-chart

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx) · [한컴 Print PDF](../../../pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2020.pdf)

#### Native

전 9쪽의 최저 점수는 98.62%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10273/aeo/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 1개를 기록했습니다. [원 PR 제출 TSV](../assets/customs-aeo-chart-numlit/head/native/437_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10273/aeo/native/source-declines.json)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/aeo/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/aeo/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/native/overlay-002.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/aeo/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/aeo/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/native/overlay-005.png)

- 7쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/aeo/native/raw-007.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/aeo/native/pdf-007.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/native/review-007.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/native/overlay-007.png)

#### fresh WASM

전 9쪽의 최저 점수는 98.60%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10273/aeo/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 2개를 기록했습니다. [원 PR 제출 TSV](../assets/customs-aeo-chart-numlit/head/wasm/437_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10273/aeo/wasm/source-declines.json)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/aeo/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/aeo/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/wasm/overlay-002.png)

- 6쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/aeo/wasm/raw-006.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/aeo/wasm/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/wasm/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/wasm/overlay-006.png)

- 7쪽 [RHWP raw](../assets/integration_20261214_unassigned/10273/aeo/wasm/raw-007.png) · [PDF raster](../assets/integration_20261214_unassigned/10273/aeo/wasm/pdf-007.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/wasm/review-007.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/wasm/overlay-007.png)

## 원 PR head의 동일 조건 재출력

제출 표에 비해 낮았던 쪽은 원 PR head와 통합 후보를 같은 PDF·글꼴 공급·출력 경로로 다시 대조했습니다.
대조한 모든 쪽에서 후보의 두 자리 raw 실루엣 점수가 원 head와 같거나 높았습니다.

| 문서 | 경로 | 환경 | 동일 PNG | 대조 |
| --- | --- | --- | ---: | --- |
| aeo | Native | Linux | 9/9 | [원 head](../assets/integration_20261214_unassigned/10273/aeo/native/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10273/aeo/native/author-comparison/candidate.tsv) |
| aeo | fresh WASM | Linux | 9/9 | [원 head](../assets/integration_20261214_unassigned/10273/aeo/wasm/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10273/aeo/wasm/author-comparison/candidate.tsv) |

[쪽별 입력·출력 해시 및 조건](../assets/integration_20261214_unassigned/author-paired-audit.json)

## Merge 후 contributor PR comment 계획

배너와 제목의 흐름 및 AEO 차트의 막대·값축·레이블을 각각 확인했습니다. 빈 문단이 있는 문서의 출력은 한컴과 같은 4쪽입니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 산업통상부 배너와 빈 문단 1쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10273/motie-empty/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10273/motie-empty/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-empty/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-empty/native/overlay-001.png) |
| 산업통상부 배너와 빈 문단 1쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-empty/wasm/overlay-001.png) |
| 산업통상부 배너와 제목 1쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10273/motie-title/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10273/motie-title/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-title/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-title/native/overlay-001.png) |
| 산업통상부 배너와 제목 1쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10273/motie-title/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10273/motie-title/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10273/motie-title/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10273/motie-title/wasm/overlay-001.png) |
| 관세청 AEO 차트와 어울림 표 2쪽 | Native | 98.62% | [raw](../assets/integration_20261214_unassigned/10273/aeo/native/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10273/aeo/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/native/overlay-002.png) |
| 관세청 AEO 차트와 어울림 표 7쪽 | Native | 99.82% | [raw](../assets/integration_20261214_unassigned/10273/aeo/native/raw-007.png) · [pdf](../assets/integration_20261214_unassigned/10273/aeo/native/pdf-007.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/native/review-007.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/native/overlay-007.png) |
| 관세청 AEO 차트와 어울림 표 2쪽 | fresh WASM | 98.60% | [raw](../assets/integration_20261214_unassigned/10273/aeo/wasm/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10273/aeo/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/wasm/overlay-002.png) |
| 관세청 AEO 차트와 어울림 표 7쪽 | fresh WASM | 99.82% | [raw](../assets/integration_20261214_unassigned/10273/aeo/wasm/raw-007.png) · [pdf](../assets/integration_20261214_unassigned/10273/aeo/wasm/pdf-007.png) · [review](../assets/integration_20261214_unassigned/10273/aeo/wasm/review-007.png) · [overlay](../assets/integration_20261214_unassigned/10273/aeo/wasm/overlay-007.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 음수 세로 오프셋의 자리차지 범위는 문단 원점 아래 부분으로 계산합니다. AEO 값축과 점별 레이블은 OOXML의 저장 속성에 대응합니다. |
| 측정·배치 일관성 | 충족 | float_placement에서 section/controls와 shape_flow로 이어지는 배치와 rhwp-ooxml-chart의 저장값 파싱·cartesian_layout을 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 배너와 표의 쪽 소속을 4쪽 출력과 대조했습니다. 차트의 행 분할은 비해당입니다. |
| 줄 소속과 점유 높이 | 충족 | 빈 host 줄과 제목 줄을 각각 대조했습니다. 차트 값과 레이블은 OOXML 저장 속성을 사용합니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
