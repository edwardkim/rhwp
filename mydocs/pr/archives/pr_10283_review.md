# PR #10283 리뷰 — 어울림 표 host 줄이 표 상자 아래에 저장된 문단은 띠를 열지 않고 표 아래로 전진 (#10266)

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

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

## Merge 후 contributor PR comment 계획

경찰청 보도자료 1쪽에서 제목 표가 어울림 표 아래에 놓이는지 확인했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 경찰청 보도자료 제목과 표 1쪽 | Native | 99.81% | [raw](../assets/integration_20261214_unassigned/10283/police/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10283/police/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10283/police/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10283/police/native/overlay-001.png) |
| 경찰청 보도자료 제목과 표 1쪽 | fresh WASM | 99.81% | [raw](../assets/integration_20261214_unassigned/10283/police/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10283/police/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10283/police/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10283/police/wasm/overlay-001.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 원본 저장줄이 표의 바깥 아래 경계에 해당할 때 어울림 띠와 본문의 출발점을 구별합니다. |
| 측정·배치 일관성 | 충족 | typeset section의 host 줄을 state 명령·transition에서 실제 배치로 전달하는 경로를 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 표 다음 제목과 본문을 확인했습니다. 표의 새 컷 규칙은 비해당입니다. |
| 줄 소속과 점유 높이 | 충족 | 표 뒤 첫 줄의 저장 원점과 본문의 기준선을 대조했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
