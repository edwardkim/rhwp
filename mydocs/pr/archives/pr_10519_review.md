# PR #10519 리뷰 — 기호 슬롯 분류와 프로그램별 전진 보존

## 최종 판정

**승인.** #8315·#8136의 이번 PR 개선 범위에 대한 원 head와 최종 후보의 동일 조건 전쪽 검증을 완료했다.

## 접수 정보

- 원 PR [#10519](https://github.com/edwardkim/rhwp/pull/10519), planet6897, head `92139ecea4bdf5843729917690fe7e44638acb19`.
- 최신 통합 base `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`. 체리픽 병합 충돌 없음.

## 변경 및 검토 범위

기호 슬롯의 Unicode 분류, HFT·TTF 원본 프로그램별 폭과 결측 기호의 공급자, 각주 자리표 슬롯 소유권. #8315·#8136의 일부 개선.

## 독립 Print 대조

원 PR과 동일한 HWP/HWPX 및 데스크톱 한컴 2020·2024 Hancom PDF Print를 사용한다. 입력·PDF SHA 및 실제 제품 빌드 확인은 공통 기록을 참조한다.

| 입력 | backend | 원 PR 최저(%) | 최신 devel 최저(%) | 최종 후보 최저(%) | 전쪽 TSV |
| --- | --- | ---: | ---: | ---: | --- |
| symbol-slot-gungsuh-2020 | native | 99.48 | 98.82 | 99.47 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-gungsuh-2020/native/silhouette.tsv) |
| symbol-slot-gungsuh-2020 | wasm | 99.48 | 98.83 | 99.47 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-gungsuh-2020/wasm/silhouette.tsv) |
| symbol-slot-gungsuh-2024 | native | 99.48 | 98.82 | 99.47 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-gungsuh-2024/native/silhouette.tsv) |
| symbol-slot-gungsuh-2024 | wasm | 99.48 | 98.83 | 99.47 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-gungsuh-2024/wasm/silhouette.tsv) |
| symbol-slot-hft-hanyang-junggothic-2020 | native | 99.12 | 96.65 | 99.46 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-hanyang-junggothic-2020/native/silhouette.tsv) |
| symbol-slot-hft-hanyang-junggothic-2020 | wasm | 98.99 | 96.53 | 99.34 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-hanyang-junggothic-2020/wasm/silhouette.tsv) |
| symbol-slot-hft-hanyang-junggothic-2024 | native | 98.58 | 96.17 | 98.88 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-hanyang-junggothic-2024/native/silhouette.tsv) |
| symbol-slot-hft-hanyang-junggothic-2024 | wasm | 98.45 | 96.10 | 98.84 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-hanyang-junggothic-2024/wasm/silhouette.tsv) |
| symbol-slot-hft-human-myeongjo-2020 | native | 99.59 | 95.44 | 99.58 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-human-myeongjo-2020/native/silhouette.tsv) |
| symbol-slot-hft-human-myeongjo-2020 | wasm | 99.57 | 95.45 | 99.58 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-human-myeongjo-2020/wasm/silhouette.tsv) |
| symbol-slot-hft-human-myeongjo-2024 | native | 98.91 | 95.24 | 98.81 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-human-myeongjo-2024/native/silhouette.tsv) |
| symbol-slot-hft-human-myeongjo-2024 | wasm | 98.80 | 95.17 | 98.81 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hft-human-myeongjo-2024/wasm/silhouette.tsv) |
| symbol-slot-hysinmyeongjo-2020 | native | 99.96 | 95.62 | 99.96 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hysinmyeongjo-2020/native/silhouette.tsv) |
| symbol-slot-hysinmyeongjo-2020 | wasm | 99.96 | 95.65 | 99.96 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hysinmyeongjo-2020/wasm/silhouette.tsv) |
| symbol-slot-hysinmyeongjo-2024 | native | 99.19 | 95.37 | 99.17 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hysinmyeongjo-2024/native/silhouette.tsv) |
| symbol-slot-hysinmyeongjo-2024 | wasm | 99.17 | 95.38 | 99.15 | [TSV](../assets/integration_20261219_10519_10532/pr10519/symbol-slot-hysinmyeongjo-2024/wasm/silhouette.tsv) |
| lang-slot-ranges-2020 | native | 98.90 | 98.88 | 98.88 | [TSV](../assets/integration_20261219_10519_10532/pr10519/lang-slot-ranges-2020/native/silhouette.tsv) |
| lang-slot-ranges-2020 | wasm | 98.90 | 98.88 | 98.88 | [TSV](../assets/integration_20261219_10519_10532/pr10519/lang-slot-ranges-2020/wasm/silhouette.tsv) |
| lang-slot-ranges-2024 | native | 98.90 | 98.88 | 98.88 | [TSV](../assets/integration_20261219_10519_10532/pr10519/lang-slot-ranges-2024/native/silhouette.tsv) |
| lang-slot-ranges-2024 | wasm | 98.91 | 98.88 | 98.88 | [TSV](../assets/integration_20261219_10519_10532/pr10519/lang-slot-ranges-2024/wasm/silhouette.tsv) |
| germany_law_ch3_resaved2020-2020 | native | 99.01 | 99.65 | 99.65 | [TSV](../assets/integration_20261219_10519_10532/pr10519/germany_law_ch3_resaved2020-2020/native/silhouette.tsv) |
| germany_law_ch3_resaved2020-2020 | wasm | 98.99 | 98.85 | 98.85 | [TSV](../assets/integration_20261219_10519_10532/pr10519/germany_law_ch3_resaved2020-2020/wasm/silhouette.tsv) |

## 원 PR 대비 검사 및 직접 판독

Mac에서는 원 PR 게시 점수와 일부 차이가 있어 원 head 및 최종 후보를 동일 Linux 호스트에서 각각 실제 빌드한 Native와 fresh WASM으로 다시 측정했다. 11가지 대조 조건, 두 backend 합계 46쪽에서 원본·PDF SHA와 공급 글꼴을 맞췄고 모든 raw 점수 및 PNG SHA가 동일했다. 원 PR 대비 하락 0쪽이다. [전쪽 비교 기록](../assets/integration_20261219_10519_10532/pr10519/original-head-control/comparison.json). 현재 devel의 2024 슬롯 범위 1쪽에 관해서는 원 PR의 독립 2024 Print 기준 프로그램 선택으로 발생하는 소폭 차이를 확인했으며 원 PR의 같은 환경 결과와 동일하다. #8315·#8136의 나머지 범위는 계속 열린 이슈로 유지한다.

## 접수·적용 기록

[원 head와 체리픽 SHA 매핑](../assets/integration_20261219_10519_10532/cherry-pick-map.json). 리뷰어 jangster77로 지정한 뒤 동일 원 head를 적용했으며, 통합 전 merge-tree 충돌 없음과 실제 체리픽을 확인했다.

## 병합 후 처리

통합 병합 SHA와 CI를 확인한 뒤 각 원 PR의 검토 결과 및 고정 raw 이미지를 존댓말 코멘트에 기록한다.
