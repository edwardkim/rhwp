# PR #10290 리뷰 — fix(layout): 중첩 표 입력 시 앞의 빈 문단 때문에 표가 밀리는 문제 수정

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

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

## Merge 후 contributor PR comment 계획

중첩 표 입력 전후와 재저장에서 쪽수와 표의 점유 위치를 확인했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 중첩 표 편집 전 2쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10290/nested-before/native/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10290/nested-before/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-before/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-before/native/overlay-002.png) |
| 중첩 표 편집 전 2쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10290/nested-before/wasm/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10290/nested-before/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-before/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-before/wasm/overlay-002.png) |
| 중첩 표 편집 후 2쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10290/nested-after/native/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10290/nested-after/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-after/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-after/native/overlay-002.png) |
| 중첩 표 편집 후 2쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10290/nested-after/wasm/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10290/nested-after/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10290/nested-after/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10290/nested-after/wasm/overlay-002.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 편집 중 빈 캐럿 전용 줄과 실제 글자·장식·표를 그리는 줄의 점유를 분리했습니다. |
| 측정·배치 일관성 | 충족 | 공통 layout의 점유 계산과 Native·WASM 인쇄, 브라우저에서 편집한 저장본을 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 새 분할 상태는 비해당입니다. 앞 문단에 입력했을 때 중첩 표와 뒤 본문 위치를 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 캐럿의 편집용 높이와 painted flow의 점유 높이를 구분했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
