# PR #9908 리뷰 — 글자처럼 취급된 그림과 한컴 2024 저장 배치

## 최종 판정

**메인터너 보정 후 수용 가능 — 이 PR이 해결하는 범위의 로컬 검증 완료.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9908](https://github.com/edwardkim/rhwp/pull/9908) · `seo-rii` |
| 원 head | `935015473d948ef1c41541d4c35bef9fc0c306d3` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Refs #5524 · 기존 종료 상태를 유지합니다. |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `4d60105eaf9743591b95f89671be3322fffec49e` | `367addc5de6748e8a6281c7d6ace1876fd64334e` |
| `92eeb60b54f8c9f49338b021159ff1bd5df2d00c` | `768c631871e3b9cae6f2c1f522d78c8c2e3c5934` |
| `935015473d948ef1c41541d4c35bef9fc0c306d3` | `399b7be16e638cd5b72b6c846db6f3da372b360c` |

## 변경과 검토 범위

저장된 줄과 인라인 그림이 같은 쪽에 남는 범위를 19·21·45·46·53쪽에서 확인한다. 24쪽 휴먼명조 본문에서 긴 줄표가 빠진 글꼴의 전진폭이 이어지는 본문의 시작을 약 5px 앞당겼다. 한컴 Print가 해당 기호에 사용한 한컴바탕의 전진폭을 공유 글꼴 측정에서 사용하도록 보정했다.

## 검증 입력과 결과

[검증 입력](../../../samples/tac-img-02.hwpx) · [회귀 검사](../../../tests/cases/issue_5524_hangul2024_compat.rs)

기준은 [데스크톱 한컴 2024 (Creator Hwp 2024 0.0.0.0) · Hancom PDF 1.3.0.550](../../../pdf/tac-img-02-hwpx-2024.pdf)입니다.
같은 원본과 기준 PDF를 96 DPI, compat 2024로 고정해 비교했습니다. 원 PR 제출 전쪽 TSV와 같은 Mac의 원 head 재측정,
최신 devel, 통합 후보를 아래에 연결했습니다.

## 메인터너 보정

커밋 `cbf756cf8900947f0247e7cbcdf4e53c4c8262bd`.

## 전쪽 비교

입력 SHA-256 `aefaf3913470056723e8e58e0fb8f8ae4054cb57b31bc764a6dba5d6c8df2975`, 기준 PDF SHA-256 `ac09959a062b0d71f41ddd51f30c190e55995f5c4af2edc13e8f55ea0904604c`.
Native Skia와 fresh WASM Canvas2D에서 각각 66쪽을 비교했습니다.

| 출력 | 후보 최저 | 원 PR 제출 | 같은 Mac 원 head 재측정 | devel | 최종 후보 |
| --- | ---: | --- | --- | --- | --- |
| Native | 99.36% | [TSV](../assets/issue_5524_tac-img-02-saved-layout/tac-img-02-native-candidate-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/original-9908-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/base-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/delivery-silhouette.tsv) |
| fresh WASM | 99.35% | [TSV](../assets/issue_5524_tac-img-02-saved-layout/tac-img-02-wasm-candidate-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/original-9908-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/base-silhouette.tsv) | [TSV](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/delivery-silhouette.tsv) |

같은 Mac에서 원 head를 다시 빌드한 결과와 페이지별로 비교했습니다. 후보 하락은 두 경로에서 0쪽입니다.
원 제출과의 차이를 포함한 [쪽별 수치 대조](../assets/integration_9900_9908_20261206/claim-comparison.json) · [원 PR–후보 raw PNG 동일성](../assets/integration_9900_9908_20261206/claim-raw-identity.json) · [실행 파일과 기준 신원](../assets/integration_9900_9908_20261206/evidence-index.json) · [보호 전쪽 비교](../assets/integration_9900_9908_20261206/protected-page-comparison.tsv).

## 변경 구간 직접 판독

### 19쪽

표 앞 실제 본문 줄과 저장 공백 줄이 살아 있고 표 아래 문단은 별도 간격을 유지합니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/raw-019.png) | ![19쪽 Native review](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/review-019.png) | ![19쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/overlay-019.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/raw-019.png) | ![19쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/review-019.png) | ![19쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/overlay-019.png) |

### 21쪽

추진 목표 도식이 표 위에 놓이고, 도식과 표 사이의 제목이 인쇄본과 같은 순서로 남습니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/raw-021.png) | ![21쪽 Native review](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/review-021.png) | ![21쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/overlay-021.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/raw-021.png) | ![21쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/review-021.png) | ![21쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/overlay-021.png) |

### 24쪽

긴 줄표 뒤 “공공 지하 데이터 표준화” 원점이 508.6px에서 513.9px로 이동했습니다. 한컴 2024 Print의 대응 원점은 513.76px입니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/raw-024.png) | ![24쪽 Native review](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/review-024.png) | ![24쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/overlay-024.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/raw-024.png) | ![24쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/review-024.png) | ![24쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/overlay-024.png) |

### 45쪽

자리차지 표 뒤에 공백 줄과 본문이 인쇄본 순서대로 이어집니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/raw-045.png) | ![45쪽 Native review](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/review-045.png) | ![45쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/overlay-045.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/raw-045.png) | ![45쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/review-045.png) | ![45쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/overlay-045.png) |

### 46쪽

표와 뒤 문단 사이에 저장된 음수 줄간격을 한 번 적용한 배치를 확인했습니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/raw-046.png) | ![46쪽 Native review](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/review-046.png) | ![46쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/overlay-046.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/raw-046.png) | ![46쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/review-046.png) | ![46쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/overlay-046.png) |

### 53쪽

세 표와 각 표 위 제목이 같은 쪽에 남고, 표와 이어지는 제목 사이 간격을 확인했습니다.

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/raw-053.png) | ![53쪽 Native review](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/review-053.png) | ![53쪽 Native overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/native/overlay-053.png) |
| fresh WASM | [PNG](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/raw-053.png) | ![53쪽 fresh WASM review](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/review-053.png) | ![53쪽 fresh WASM overlay](../assets/integration_9900_9908_20261206/claims/tac-img-02/wasm/overlay-053.png) |

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
