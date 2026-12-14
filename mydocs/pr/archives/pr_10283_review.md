# PR #10283 리뷰 — 어울림 표 host 줄이 표 상자 아래에 저장된 문단은 띠를 열지 않고 표 아래로 전진 (#10266)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10283) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `1607273015ac78b19e5d9c753fd41ea3796f5f8e`, 체리픽 순서 8/16, 적용 전 `1cd27d6202d6573db85dd6a849fb84e4297f9c98`, 적용 후 `7d27de4f069de05460e78bf95a90ee635d230985`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10283/applied-commits.txt)

## 변경과 검토 범위

표 뒤에 저장된 host 첫 줄이 어울림 띠 안으로 들어가지 않도록 표의 바깥 아래 경계와 문단 시작을 대조합니다. 경찰 보도자료 제목 표와 본문의 위치가 확인 지점입니다.

## 검증

검사 항목은 `issue_10266_host_line_below_square_table`입니다.

### police_press_square_header_host_line_below

Hwp 2024 13.0.0.564 / Hancom PDF 1.3.0.404 · compat 2024 · 96 DPI. [원본](../../../samples/issue10266/police_press_square_header_host_line_below.hwp) · [한컴 Print PDF](../../../pdf/issue10266/police_press_square_header_host_line_below-2024.pdf)

#### Native

전 2쪽의 최저 점수는 99.81%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10283/police/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10266/native/police_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10283/police/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10283/police/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10283/police/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10283/police/native/overlay-001.png)

#### fresh WASM

전 2쪽의 최저 점수는 99.81%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10283/police/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10266/wasm/police_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10283/police/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10283/police/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10283/police/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10283/police/wasm/overlay-001.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
