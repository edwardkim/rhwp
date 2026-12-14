# PR #10280 리뷰 — 수정: 안쪽·바깥쪽 가로 정렬을 쪽 번호의 홀짝에 따라 좌우로 푼다 (#10206)

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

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

## Merge 후 contributor PR comment 계획

8·10쪽의 Inside/Outside 방향을 짝수 쪽의 물리적 좌우와 대조했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 안쪽·바깥쪽 좌우 배치 8쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10280/aligns/native/raw-008.png) · [pdf](../assets/integration_20261214_unassigned/10280/aligns/native/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/native/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/native/overlay-008.png) |
| 안쪽·바깥쪽 좌우 배치 10쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10280/aligns/native/raw-010.png) · [pdf](../assets/integration_20261214_unassigned/10280/aligns/native/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/native/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/native/overlay-010.png) |
| 안쪽·바깥쪽 좌우 배치 8쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10280/aligns/wasm/raw-008.png) · [pdf](../assets/integration_20261214_unassigned/10280/aligns/wasm/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/wasm/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/wasm/overlay-008.png) |
| 안쪽·바깥쪽 좌우 배치 10쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10280/aligns/wasm/raw-010.png) · [pdf](../assets/integration_20261214_unassigned/10280/aligns/wasm/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10280/aligns/wasm/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10280/aligns/wasm/overlay-010.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 안쪽·바깥쪽 가로 정렬은 물리 쪽 번호의 홀짝에 따라 좌우를 선택합니다. |
| 측정·배치 일관성 | 충족 | shape 모델의 HorzAlign 해석을 float·cell·header/footer 배치가 소비합니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 비해당 | 새 컷·이월 규칙은 비해당입니다. 홀수·짝수 쪽에 놓인 개체의 위치를 대조했습니다. |
| 줄 소속과 점유 높이 | 비해당 | 줄 소속과 높이는 비해당입니다. 수평 물리 방향을 확인했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
