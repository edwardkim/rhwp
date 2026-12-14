# PR #10291 리뷰 — 수정: 다단 나누기로 쌓인 다단 구역 간격과 이어진 단의 글자처럼 취급 표 위치 (#10288)

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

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

## Merge 후 contributor PR comment 계획

다단 나누기 뒤 구역 간 간격과 2쪽의 인라인 표가 오른쪽 단에 놓이는 위치를 확인했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 대구 교육카드 다단 구역 2쪽 | Native | 99.16% | [raw](../assets/integration_20261214_unassigned/10291/daegu/native/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10291/daegu/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10291/daegu/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10291/daegu/native/overlay-002.png) |
| 대구 교육카드 다단 구역 2쪽 | fresh WASM | 99.16% | [raw](../assets/integration_20261214_unassigned/10291/daegu/wasm/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10291/daegu/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10291/daegu/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10291/daegu/wasm/overlay-002.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 다단 구역에 유효한 저장 줄 높이를 사용합니다. 본문 범위를 벗어나는 저장 위치를 구역 높이로 수용하는 조건을 제한했습니다. |
| 측정·배치 일관성 | 충족 | section/columns의 구역 경계와 paragraph/content에서 인라인 표를 예약하는 지점을 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 다단 구역 사이의 물리 공간과 이어진 단 첫 인라인 표, 후속 본문 소속을 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 다단 시작점의 저장줄 좌표와 표가 속한 단의 위치를 확인했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
