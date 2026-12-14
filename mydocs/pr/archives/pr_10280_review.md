# PR #10280 리뷰 — 수정: 안쪽·바깥쪽 가로 정렬을 쪽 번호의 홀짝에 따라 좌우로 푼다 (#10206)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10280) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `62bbe70f21139376e8d2b7fd01a353f5a067345d`, 체리픽 순서 5/16, 적용 전 `3e21afd7416813dbeaf30194d0769d67aec2e5c8`, 적용 후 `01b44e5282417458da3bb162e9fcf2b68f1c0656`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10280/applied-commits.txt)

## 변경과 검토 범위

안쪽·바깥쪽의 물리적 방향을 공통 HorzAlign 계산에서 쪽 번호 홀짝으로 결정합니다. 제출 TSV는 한컴 2024 PDF를 compat 2022로 측정했다고 명시하여 원 PR과의 대조에 같은 옵션을 적용했습니다.

## 검증

검사 항목은 `issue_10206_inside_outside_page_parity`입니다.

### aligns

Hwp 2024 13.0.0.564 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/hml/aligns.hml) · [한컴 Print PDF](../../../pdf/issue_9031/aligns-2024.pdf)

#### Native

전 16쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10280/aligns/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10206/native/aligns_silhouette.tsv)

- 8쪽 [RHWP raw](../assets/integration_20261214_unassigned/10280/aligns/native/raw-008.png) · [PDF raster](../assets/integration_20261214_unassigned/10280/aligns/native/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/native/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/native/overlay-008.png)

- 10쪽 [RHWP raw](../assets/integration_20261214_unassigned/10280/aligns/native/raw-010.png) · [PDF raster](../assets/integration_20261214_unassigned/10280/aligns/native/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/native/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/native/overlay-010.png)

#### fresh WASM

전 16쪽의 최저 점수는 100.00%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10280/aligns/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10206/wasm/aligns_silhouette.tsv)

- 8쪽 [RHWP raw](../assets/integration_20261214_unassigned/10280/aligns/wasm/raw-008.png) · [PDF raster](../assets/integration_20261214_unassigned/10280/aligns/wasm/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/wasm/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/wasm/overlay-008.png)

- 10쪽 [RHWP raw](../assets/integration_20261214_unassigned/10280/aligns/wasm/raw-010.png) · [PDF raster](../assets/integration_20261214_unassigned/10280/aligns/wasm/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/wasm/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/wasm/overlay-010.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
