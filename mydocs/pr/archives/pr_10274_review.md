# PR #10274 리뷰 — fix(layout): 저장 세로 위치가 되감긴 글자처럼 취급 표의 쪽 경계 판정 수정

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10274) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `f73d8118fb3c021bd50bfc4d774eef2ac6fb0c75`, 체리픽 순서 2/16, 적용 전 `82ab6fed1b8141eb83c22be9812edaa9e2c84de0`, 적용 후 `45e677c162b92ebd7814da3ea4597891f3e7642b`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10274/applied-commits.txt)

## 변경과 검토 범위

바로 앞 유효 저장 줄보다 vpos가 되감긴 표의 단 영점 인증을 제한합니다. 앞 문단을 편집해 저장 위치가 무효화된 경우에는 해당 위치를 증거에서 제외합니다. 2쪽 제목과 3쪽 본문의 쪽 소속이 주요 대조입니다.

## 검증

검사 항목은 `rda_attachment_title_stored_tac_rewind`입니다.

### 156793348-attachment-title-rewind

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/rda-stored-tac-rewind/156793348-attachment-title-rewind.hwpx) · [한컴 Print PDF](../../../pdf/rda-stored-tac-rewind/156793348-attachment-title-rewind-2020.pdf)

#### Native

전 3쪽의 최저 점수는 99.98%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10274/rewind/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-stored-tac-rewind/head/native/348_silhouette.tsv)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/native/overlay-002.png)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/native/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/native/overlay-003.png)

#### fresh WASM

전 3쪽의 최저 점수는 99.98%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10274/rewind/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-stored-tac-rewind/head/wasm/348_silhouette.tsv)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/wasm/overlay-002.png)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/wasm/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/wasm/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/wasm/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/wasm/overlay-003.png)

## Merge 후 contributor PR comment 계획

저장 vpos가 되감긴 표에서 2쪽의 제목과 3쪽의 본문 배치를 확인했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 현장 방문 계획 제목과 본문 2쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10274/rewind/native/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10274/rewind/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/native/overlay-002.png) |
| 현장 방문 계획 제목과 본문 3쪽 | Native | 99.98% | [raw](../assets/integration_20261214_unassigned/10274/rewind/native/raw-003.png) · [pdf](../assets/integration_20261214_unassigned/10274/rewind/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/native/overlay-003.png) |
| 현장 방문 계획 제목과 본문 2쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10274/rewind/wasm/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10274/rewind/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/wasm/overlay-002.png) |
| 현장 방문 계획 제목과 본문 3쪽 | fresh WASM | 99.98% | [raw](../assets/integration_20261214_unassigned/10274/rewind/wasm/raw-003.png) · [pdf](../assets/integration_20261214_unassigned/10274/rewind/wasm/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/wasm/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/wasm/overlay-003.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 되감긴 vpos를 현재 단의 영점으로 수용하는 조건을 제한합니다. 편집으로 무효화된 선행 저장줄을 재사용하는 경우를 분리합니다. |
| 측정·배치 일관성 | 충족 | typeset의 stored_tac 수용 조건에서 현재 쪽을 배정하는 경로를 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 되감김 경계에 놓인 2쪽 제목과 3쪽 본문의 순서, 영점 인증 반례를 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 앞 문단의 유효 저장줄과 현재 표의 저장 vpos를 비교합니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
