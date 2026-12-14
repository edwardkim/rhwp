# PR #10275 리뷰 — fix(wmf, layout): 일자리행정통계 차트의 대체 물음표와 표의 행 경계·위 여백 수정

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10275) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `2efe51ff49026300e5fbb73cda3e08190dda37bf`, 체리픽 순서 3/16, 적용 전 `45e677c162b92ebd7814da3ea4597891f3e7642b`, 적용 후 `dd7e5965b33f4123f6a4b8e4a1cc1b665019f6a2`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10275/applied-commits.txt)

## 변경과 검토 범위

WMF 대체 물음표는 전진량 0만으로 일괄 제거하지 않고 원문·장치 위치가 대응하는 내장 EMF를 확인합니다. 표의 닫는 행과 첫 저장 줄 뒤 위 여백을 함께 검토합니다.

## 검증

검사 항목은 `wmf_zero_advance_replacement_char`, `jobs_admin_stats_table_frames`입니다.

### 156793334-jobs-admin-stats-chart

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx) · [한컴 Print PDF](../../../pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart-2020.pdf)

#### Native

전 66쪽의 최저 점수는 98.34%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10275/jobs/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 16개를 기록했습니다. [원 PR 제출 TSV](../assets/wmf-zero-advance-replacement-char/head/native/334_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10275/jobs/native/source-declines.json)

- 13쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-013.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-013.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-013.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-013.png)

- 14쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-014.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-014.png)

- 21쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-021.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-021.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-021.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-021.png)

- 48쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-048.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-048.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-048.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-048.png)

#### fresh WASM

전 66쪽의 최저 점수는 98.31%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10275/jobs/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 42개를 기록했습니다. [원 PR 제출 TSV](../assets/wmf-zero-advance-replacement-char/head/wasm/334_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10275/jobs/wasm/source-declines.json)

- 14쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-014.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-014.png)

- 21쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-021.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-021.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-021.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-021.png)

- 39쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-039.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-039.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-039.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-039.png)

- 48쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-048.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-048.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-048.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-048.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
