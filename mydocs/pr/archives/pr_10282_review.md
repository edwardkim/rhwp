# PR #10282 리뷰 — 수정: 음수로 저장된 개체 현재 높이(세로 뒤집힘)와 부동 여러 문단 글상자 표시 높이 (#10242)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10282) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `66e20ca2513209ba4889bcaac15afa98c3dba0af`, 체리픽 순서 7/16, 적용 전 `23e31737b7feef2754c346178a5441a89595f72e`, 적용 후 `1cd27d6202d6573db85dd6a849fb84e4297f9c98`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10282/applied-commits.txt)

## 변경과 검토 범위

음수 저장 높이의 절댓값, 회전 개체의 외곽 높이, 저장 글줄이 채우는 글상자의 프레임 높이를 구분합니다. 울산 문서 1·9쪽, 회전 6쪽과 편람 글상자 사례를 검토합니다.

## 검증

검사 항목은 `issue_10242_negative_current_height`입니다.

### ulsan_edu_service_charter

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/issue10242/ulsan_edu_service_charter.hwp) · [한컴 Print PDF](../../../pdf/issue10242/ulsan_edu_service_charter-hancom2020.pdf)

#### Native

전 39쪽의 최저 점수는 99.86%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/ulsan/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 24개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/native/ulsan_edu_service_charter_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/ulsan/native/source-declines.json)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-001.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-005.png)

- 9쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-009.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-009.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-009.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-009.png)

#### fresh WASM

전 39쪽의 최저 점수는 99.84%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/ulsan/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 34개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/wasm/ulsan_edu_service_charter_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/ulsan/wasm/source-declines.json)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-001.png)

- 9쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-009.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-009.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-009.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-009.png)

- 19쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-019.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-019.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-019.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-019.png)

### 30098_indent_over_stored_cs

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/issue4690/30098_indent_over_stored_cs.hwp) · [한컴 Print PDF](../../../pdf/issue10242/30098_indent_over_stored_cs-hancom2020.pdf)

#### Native

전 15쪽의 최저 점수는 99.88%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/rotation/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 3개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/native/30098_indent_over_stored_cs_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/rotation/native/source-declines.json)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/native/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/native/overlay-003.png)

- 6쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/native/raw-006.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/native/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/native/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/native/overlay-006.png)

#### fresh WASM

전 15쪽의 최저 점수는 99.80%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/rotation/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 5개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/wasm/30098_indent_over_stored_cs_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/rotation/wasm/source-declines.json)

- 6쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/wasm/raw-006.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/wasm/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/wasm/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/wasm/overlay-006.png)

- 8쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/wasm/raw-008.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/wasm/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/wasm/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/wasm/overlay-008.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
