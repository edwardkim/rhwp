# PR #10290 리뷰 — fix(layout): 중첩 표 입력 시 앞의 빈 문단 때문에 표가 밀리는 문제 수정

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10290) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `9596c12f017d14bdaee819edfe41e27411cf9aac`, 체리픽 순서 9/16, 적용 전 `7d27de4f069de05460e78bf95a90ee635d230985`, 적용 후 `42a6d890a54f0da0c9ec5a4cba647564b5f8696a`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10290/applied-commits.txt)

## 변경과 검토 범위

편집 중 빈 캐럿 전용 줄의 대체 높이를 painted flow 하한에서 제외합니다. 실제 글자나 장식이 있는 줄과 표는 계속 점유하게 하며, 수정 입력과 HWP·HWPX 재열기에서 중첩 표의 위치를 비교합니다.

## 검증

검사 항목은 `nested_table_typing_position`입니다.

### nested-table-typing

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../tests/fixtures/nested-table-typing/nested-table-typing.hwp) · [한컴 Print PDF](../../../pdf/nested-table-typing/nested-table-typing-2020.pdf)

#### Native

전 2쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10290/nested-before/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/nested-table-typing/nested-table-typing-native.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-before/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-before/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10290/nested-before/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-before/native/overlay-001.png)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-before/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-before/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-before/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-before/native/overlay-002.png)

#### fresh WASM

전 2쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10290/nested-before/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/nested-table-typing/nested-table-typing-wasm.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-before/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-before/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10290/nested-before/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-before/wasm/overlay-001.png)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-before/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-before/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-before/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-before/wasm/overlay-002.png)

### nested-table-typing-edited

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../tests/fixtures/nested-table-typing/nested-table-typing-edited.hwp) · [한컴 Print PDF](../../../pdf/nested-table-typing/nested-table-typing-edited-2020.pdf)

#### Native

전 2쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10290/nested-after/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/nested-table-typing/nested-table-typing-edited-native.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-after/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-after/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10290/nested-after/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-after/native/overlay-001.png)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-after/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-after/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-after/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-after/native/overlay-002.png)

#### fresh WASM

전 2쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10290/nested-after/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/nested-table-typing/nested-table-typing-edited-wasm.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-after/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-after/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10290/nested-after/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-after/wasm/overlay-001.png)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10290/nested-after/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10290/nested-after/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-after/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-after/wasm/overlay-002.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
