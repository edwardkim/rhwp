# PR #10276 리뷰 — fix(renderer): 홀로 놓인 이체자 선택자의 전진 폭과 표 다음 줄의 그림 위치 수정

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10276) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `16848b70c4972a4a03d66e2a6b19b32187e09171`, 체리픽 순서 4/16, 적용 전 `dd7e5965b33f4123f6a4b8e4a1cc1b665019f6a2`, 적용 후 `3e21afd7416813dbeaf30194d0769d67aec2e5c8`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10276/applied-commits.txt)

## 변경과 검토 범위

기저 한자 없이 홀로 놓인 IVS의 전각 전진을 적용하고, 기저와 선택자가 서식 경계로 나뉜 경우에는 결합 측정합니다. 같은 문단에서 표 뒤에 오는 그림은 앞 표의 저장 첫 줄 원점을 사용합니다.

## 검증

검사 항목은 `orphan_ivs_fullwidth_advance`입니다.

### 156793376-orphan-ivs-bullet

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx) · [한컴 Print PDF](../../../pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet-2020.pdf)

#### Native

전 5쪽의 최저 점수는 99.35%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10276/ivs/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 2개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-orphan-ivs-advance/head/native/376_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10276/ivs/native/source-declines.json)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/native/overlay-002.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/native/overlay-005.png)

#### fresh WASM

전 5쪽의 최저 점수는 99.36%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10276/ivs/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 2개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-orphan-ivs-advance/head/wasm/376_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10276/ivs/wasm/source-declines.json)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/wasm/overlay-002.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/wasm/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/wasm/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/wasm/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/wasm/overlay-005.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
