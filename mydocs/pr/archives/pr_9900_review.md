# PR #9900 리뷰 — 고용형태현황공시결과 0254의 페이지 상단 표·그림·중첩 표

## 최종 판정

**메인터너 보정 후 수용 가능 — 이 PR이 해결하는 범위의 로컬 검증 완료.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9900](https://github.com/edwardkim/rhwp/pull/9900) · `planet6897` |
| 원 head | `3c3fd0ed7592c921b1dc38557af7193273a4365a` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Refs #9833 · 0254 검증 범위. 07362는 계속 추적합니다. |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `d516cb79f4c83e1e7e625a43039a70ccea7165d5` | `f0f5c63921f7fce336356e66b7b45b57e5372988` |
| `3c3fd0ed7592c921b1dc38557af7193273a4365a` | `b4f6ea27e421af7ae56ffd82b664794f3cbeca08` |

## 변경과 검토 범위

5쪽 구역 끝 표의 앞 간격, 12쪽 용지 기준 차트 두 개의 소유 쪽, 13쪽 다음 쪽에 재개된 중첩 표의 문단 간격을 확인한다. 최신 devel의 단 흐름 하단 조회와 원 PR의 쪽 기준 사각형 조회가 같은 위치에서 충돌했다. 두 메서드와 호출 경로를 보존했다. 제출 TSV 4개의 줄 끝을 LF로 통일했다.

## 검증 입력과 결과

[검증 입력](../../../samples/issue9833/employment_status_0254.hwp) · [회귀 검사](../../../tests/cases/issue_9833_employment_status_page_frames.rs)

기준은 [데스크톱 한컴 2020 (11.0.0.9172) · Hancom PDF 1.3.0.550](../../../pdf/issue9833/employment_status_0254-2020.pdf)입니다.
같은 원본과 기준 PDF를 96 DPI, compat 2022로 고정해 비교했습니다. 원 PR 제출 전쪽 TSV와 같은 Mac의 원 head 재측정,
최신 devel, 통합 후보를 아래에 연결했습니다.

## 메인터너 보정

커밋 `f0f5c63921f7fce336356e66b7b45b57e5372988`, `89c36c078bdc35d241cf946ea921b705a6d3927f`.

## 전쪽 비교

입력 SHA-256 `34b8ecb5a131bfbebe6d75b2ce9db6c596b18844b1db40d13ed0160afbcdb737`, 기준 PDF SHA-256 `f2893e4c106b4400ac7b0226010b41542f985cb37a7cd2e5d1c3c82ab4558990`.
Native Skia와 fresh WASM Canvas2D에서 각각 32쪽을 비교했습니다.

| 출력 | 후보 최저 | 원 PR 제출 | 같은 Mac 원 head 재측정 | devel | 최종 후보 |
| --- | ---: | --- | --- | --- | --- |
| Native | 99.49% | [TSV](../assets/issue_9833/candidate/employment_status_0254_native_silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/employment-0254/native/original-9900-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/employment-0254/native/base-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/employment-0254/native/delivery-silhouette.tsv) |
| fresh WASM | 99.49% | [TSV](../assets/issue_9833/candidate/employment_status_0254_wasm_silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/original-9900-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/base-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/delivery-silhouette.tsv) |

같은 Mac에서 원 head를 다시 빌드한 결과와 페이지별로 비교했습니다. 후보 하락은 두 경로에서 0쪽입니다.
원 제출과의 차이를 포함한 [쪽별 수치 대조](../assets/integration_9900_9908_20261206/claim-comparison.json) · [원 PR–후보 raw PNG 동일성](../assets/integration_9900_9908_20261206/claim-raw-identity.json) · [실행 파일과 기준 신원](../assets/integration_9900_9908_20261206/evidence-index.json) · [보호 전쪽 비교](../assets/integration_9900_9908_20261206/protected-page-comparison.tsv).

## 변경 구간 직접 판독

### 5쪽

구역 끝 표가 새 쪽에 놓일 때 앞 간격이 남고 표 내용과 테두리가 같이 이동합니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/employment-0254/native/raw-005.png) | ![5쪽 Native review](../assets/integration_9900_9908_20261206/claims/employment-0254/native/review-005.png) | ![5쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/employment-0254/native/overlay-005.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/raw-005.png) | ![5쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/review-005.png) | ![5쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/overlay-005.png) |

### 12쪽

상단 소속외근로자 비율과 하단 연도 비교 차트가 각각 용지 안의 기준 위치에 남습니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/employment-0254/native/raw-012.png) | ![12쪽 Native review](../assets/integration_9900_9908_20261206/claims/employment-0254/native/review-012.png) | ![12쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/employment-0254/native/overlay-012.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/raw-012.png) | ![12쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/review-012.png) | ![12쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/overlay-012.png) |

### 13쪽

앞 쪽에서 이어진 표 안쪽의 중첩 표와 그 위 본문의 간격을 확인했습니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/employment-0254/native/raw-013.png) | ![13쪽 Native review](../assets/integration_9900_9908_20261206/claims/employment-0254/native/review-013.png) | ![13쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/employment-0254/native/overlay-013.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/raw-013.png) | ![13쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/review-013.png) | ![13쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/employment-0254/wasm/overlay-013.png) |

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
