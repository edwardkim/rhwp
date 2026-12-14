# PR #10291 리뷰 — 수정: 다단 나누기로 쌓인 다단 구역 간격과 이어진 단의 글자처럼 취급 표 위치 (#10288)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10291) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `3ef4fafeb8adb34c1c685d15216dcba84e918a80`, 체리픽 순서 10/16, 적용 전 `42a6d890a54f0da0c9ec5a4cba647564b5f8696a`, 적용 후 `972f44ce940a7b525ecaaa247ccd15f5b52cace7`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10291/applied-commits.txt)

## 변경과 검토 범위

같은 쪽에서 쌓인 다단 구역 높이를 해당 구역의 저장 줄들로 계산합니다. 본문 가용 높이를 넘는 저장 위치를 구역 높이로 쓰지 않는 조건 및 후속 단에서 인라인 표의 소속을 확인합니다.

## 검증

검사 항목은 `issue_10288_stacked_column_zones`입니다.

### daegu_edu_card_notice

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/issue10288/daegu_edu_card_notice.hwp) · [한컴 Print PDF](../../../pdf/issue10288/daegu_edu_card_notice-hancom2020.pdf)

#### Native

전 2쪽의 최저 점수는 99.16%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10291/daegu/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10288/native/daegu_edu_card_notice_silhouette.tsv)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10291/daegu/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10291/daegu/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10291/daegu/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10291/daegu/native/overlay-002.png)

#### fresh WASM

전 2쪽의 최저 점수는 99.16%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10291/daegu/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10288/wasm/daegu_edu_card_notice_silhouette.tsv)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10291/daegu/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10291/daegu/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10291/daegu/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10291/daegu/wasm/overlay-002.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
