# PR #10281 리뷰 — fix(layout): 한 문단에서 떠 있는 표와 인라인 표 사이의 간격 보존

## 최종 판정

**메인터너 보정 후 수용 가능 — 같은 문단의 선행 부동 표와 인라인 표 배치의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10281) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `bdb6e862202d56944d65877d92bd67526a3682a7`, 체리픽 순서 6/16, 적용 전 `01b44e5282417458da3bb162e9fcf2b68f1c0656`, 적용 후 `23e31737b7feef2754c346178a5441a89595f72e`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10281/applied-commits.txt)

## 변경과 검토 범위

한 문단의 떠 있는 선행 표와 인라인 표 줄을 따로 점유시키며, 선행 표의 양의 오프셋 위에 줄이 들어가는지는 공통 경로가 확인합니다.

## 메인터너 보정

체리픽 충돌에서 #10233의 설명과 선행 부동 표의 독립 배치 함수를 함께 보존했습니다.

## 검증

검사 항목은 `mixed_float_inline_table_flow`입니다.

### moe-grading-standards-2026

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../tests/fixtures/institution-rendering/moe-grading-standards-2026.hwpx) · [한컴 Print PDF](../../../pdf/institution-rendering/moe-grading-standards-2026-hwpx-2020.pdf)

#### Native

전 5쪽의 최저 점수는 99.99%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10281/institution/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/institution-091/native.tsv)

- 4쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/native/raw-004.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/native/pdf-004.png) · [review](../assets/integration_20261214_unassigned/10281/institution/native/review-004.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/native/overlay-004.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10281/institution/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/native/overlay-005.png)

#### fresh WASM

전 5쪽의 최저 점수는 99.99%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10281/institution/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/institution-091/wasm.tsv)

- 4쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/wasm/raw-004.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/wasm/pdf-004.png) · [review](../assets/integration_20261214_unassigned/10281/institution/wasm/review-004.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/wasm/overlay-004.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/wasm/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/wasm/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10281/institution/wasm/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/wasm/overlay-005.png)

## Merge 후 contributor PR comment 계획

떠 있는 선행 표와 인라인 표를 독립 배치하는 수정은 통합에 반영했습니다. 체리픽 충돌에서 #10233의 기존 설명과 이 PR의 실제 배치 함수를 함께 보존했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 교육부 내신평가 대응 자료의 두 표 1쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10281/institution/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10281/institution/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10281/institution/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/native/overlay-001.png) |
| 교육부 내신평가 대응 자료의 두 표 1쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10281/institution/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10281/institution/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10281/institution/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/wasm/overlay-001.png) |
| 편람의 보호 대조 130쪽 | Native | 99.97% | [raw](../assets/integration_20261214_unassigned/10281/handbook/native/raw-130.png) · [pdf](../assets/integration_20261214_unassigned/10281/handbook/native/pdf-130.png) · [review](../assets/integration_20261214_unassigned/10281/handbook/native/review-130.png) · [overlay](../assets/integration_20261214_unassigned/10281/handbook/native/overlay-130.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 떠 있는 선행 표는 독립 프레임, 인라인 표는 저장 줄을 점유합니다. 충돌을 해결하면서 #10233의 설명을 보존했습니다. |
| 측정·배치 일관성 | 충족 | paragraph_flow·float_placement의 흐름 결과를 layout에서 소비하는 지점을 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 선행 표의 독립 점유, 인라인 표, 뒤 본문의 순서 및 위치를 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 표의 저장줄과 바깥 프레임에 의해 각 표의 점유를 계산하는 점을 확인했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
