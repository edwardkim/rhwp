# PR #10282 리뷰 — 수정: 음수로 저장된 개체 현재 높이(세로 뒤집힘)와 부동 여러 문단 글상자 표시 높이 (#10242)

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10282) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `66e20ca2513209ba4889bcaac15afa98c3dba0af`, 체리픽 순서 7/16, 적용 전 `23e31737b7feef2754c346178a5441a89595f72e`, 적용 후 `1cd27d6202d6573db85dd6a849fb84e4297f9c98`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10282/applied-commits.txt)

## 변경과 검토 범위

음수 저장 높이의 절댓값, 회전 개체의 외곽 높이, 저장 글줄이 채우는 글상자의 프레임 높이를 구분합니다. 울산 문서 1·9쪽, 회전 6쪽과 편람 글상자 사례를 검토합니다.

## 검증

검사 항목은 `issue_10242_negative_current_height`입니다.

### ulsan_edu_service_charter

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/issue10242/ulsan_edu_service_charter.hwp) · [한컴 Print PDF](../../../pdf/issue10242/ulsan_edu_service_charter-hancom2020.pdf)

#### Native

전 39쪽의 최저 점수는 99.86%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/ulsan/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 24개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/native/ulsan_edu_service_charter_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/ulsan/native/source-declines.json)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-001.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-005.png)

- 9쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-009.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-009.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-009.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-009.png)

#### fresh WASM

전 39쪽의 최저 점수는 99.84%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/ulsan/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 34개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/wasm/ulsan_edu_service_charter_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/ulsan/wasm/source-declines.json)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-001.png)

- 9쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-009.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-009.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-009.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-009.png)

- 19쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-019.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-019.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-019.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-019.png)

### 30098_indent_over_stored_cs

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/issue4690/30098_indent_over_stored_cs.hwp) · [한컴 Print PDF](../../../pdf/issue10242/30098_indent_over_stored_cs-hancom2020.pdf)

#### Native

전 15쪽의 최저 점수는 99.88%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/rotation/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 3개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/native/30098_indent_over_stored_cs_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/rotation/native/source-declines.json)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/native/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/native/overlay-003.png)

- 6쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/native/raw-006.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/native/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/native/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/native/overlay-006.png)

#### fresh WASM

전 15쪽의 최저 점수는 99.80%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10282/rotation/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 5개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10242/wasm/30098_indent_over_stored_cs_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10282/rotation/wasm/source-declines.json)

- 6쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/wasm/raw-006.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/wasm/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/wasm/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/wasm/overlay-006.png)

- 8쪽 [RHWP raw](../assets/integration_20261214_unassigned/10282/rotation/wasm/raw-008.png) · [PDF raster](../assets/integration_20261214_unassigned/10282/rotation/wasm/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/wasm/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/wasm/overlay-008.png)

## 원 PR head의 동일 조건 재출력

제출 표에 비해 낮았던 쪽은 원 PR head와 통합 후보를 같은 PDF·글꼴 공급·출력 경로로 다시 대조했습니다.
대조한 모든 쪽에서 후보의 두 자리 raw 실루엣 점수가 원 head와 같거나 높았습니다.

| 문서 | 경로 | 환경 | 동일 PNG | 대조 |
| --- | --- | --- | ---: | --- |
| ulsan | Native | macOS | 39/39 | [원 head](../assets/integration_20261214_unassigned/10282/ulsan/native/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10282/ulsan/native/author-comparison/candidate.tsv) |
| rotation | Native | macOS | 15/15 | [원 head](../assets/integration_20261214_unassigned/10282/rotation/native/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10282/rotation/native/author-comparison/candidate.tsv) |
| ulsan | fresh WASM | macOS | 39/39 | [원 head](../assets/integration_20261214_unassigned/10282/ulsan/wasm/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10282/ulsan/wasm/author-comparison/candidate.tsv) |
| rotation | fresh WASM | macOS | 15/15 | [원 head](../assets/integration_20261214_unassigned/10282/rotation/wasm/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10282/rotation/wasm/author-comparison/candidate.tsv) |

[쪽별 입력·출력 해시 및 조건](../assets/integration_20261214_unassigned/author-paired-audit.json)

## Merge 후 contributor PR comment 계획

울산 문서의 1·9쪽, 회전 반례 6쪽, 편람의 글상자 반례 8쪽을 대조했습니다. 울산·회전 문서의 원 head와 후보는 Native·WASM 108쪽의 PNG가 모두 같았습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 울산교육 행정서비스헌장 1쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-001.png) |
| 울산교육 행정서비스헌장 9쪽 | Native | 99.97% | [raw](../assets/integration_20261214_unassigned/10282/ulsan/native/raw-009.png) · [pdf](../assets/integration_20261214_unassigned/10282/ulsan/native/pdf-009.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/native/review-009.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/native/overlay-009.png) |
| 울산교육 행정서비스헌장 1쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-001.png) |
| 울산교육 행정서비스헌장 9쪽 | fresh WASM | 99.97% | [raw](../assets/integration_20261214_unassigned/10282/ulsan/wasm/raw-009.png) · [pdf](../assets/integration_20261214_unassigned/10282/ulsan/wasm/pdf-009.png) · [review](../assets/integration_20261214_unassigned/10282/ulsan/wasm/review-009.png) · [overlay](../assets/integration_20261214_unassigned/10282/ulsan/wasm/overlay-009.png) |
| 270도 회전 묶음 6쪽 | Native | 99.99% | [raw](../assets/integration_20261214_unassigned/10282/rotation/native/raw-006.png) · [pdf](../assets/integration_20261214_unassigned/10282/rotation/native/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/native/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/native/overlay-006.png) |
| 270도 회전 묶음 6쪽 | fresh WASM | 99.99% | [raw](../assets/integration_20261214_unassigned/10282/rotation/wasm/raw-006.png) · [pdf](../assets/integration_20261214_unassigned/10282/rotation/wasm/pdf-006.png) · [review](../assets/integration_20261214_unassigned/10282/rotation/wasm/review-006.png) · [overlay](../assets/integration_20261214_unassigned/10282/rotation/wasm/overlay-006.png) |
| 편람 HWPX의 글상자 정상 대조 8쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10282/handbook/native/raw-008.png) · [pdf](../assets/integration_20261214_unassigned/10282/handbook/native/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10282/handbook/native/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10282/handbook/native/overlay-008.png) |
| 편람 HWPX의 글상자 정상 대조 8쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10282/handbook/wasm/raw-008.png) · [pdf](../assets/integration_20261214_unassigned/10282/handbook/wasm/pdf-008.png) · [review](../assets/integration_20261214_unassigned/10282/handbook/wasm/review-008.png) · [overlay](../assets/integration_20261214_unassigned/10282/handbook/wasm/overlay-008.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 음수 저장 높이는 실제 크기와 반전을 구별합니다. 회전 외곽과 글상자 본문의 범위를 독립 Print로 확인했습니다. |
| 측정·배치 일관성 | 충족 | shape에서 구한 높이를 shape_layout·overlay_textbox가 사용하는 경로를 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 새 컷·이월 규칙은 비해당입니다. 부동 프레임의 여러 문단과 쪽별 점유를 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 회전 프레임의 외곽과 본문 저장줄의 높이를 구분했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
