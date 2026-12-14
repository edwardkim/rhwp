# PR #10273 리뷰 — fix(layout, chart): 음수 오프셋 배너의 본문 점유와 AEO 막대 차트의 값·눈금·레이블 수정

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

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
