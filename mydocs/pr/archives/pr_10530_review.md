# PR #10530 리뷰 — 정규화 사본의 메모 키 원본 주소 검증

## 최종 판정

**승인.** #10479 해결 범위의 전체 대조 및 동일 환경 재검증을 완료했다.

## 접수 정보

- 원 PR [#10530](https://github.com/edwardkim/rhwp/pull/10530), planet6897, head `f9692874f042ee33eb3b8143031e23ac713bf9d7`.
- 최신 통합 base `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`. 체리픽 병합 충돌 없음.

## 변경 및 검토 범위

표·칸 배치 memo의 원본 주소 범위, 사본 폐기 때 행 원점·이전 상태 소유 확인. #10479 해결. 독립 기준으로 확인한 두 입력.

## 독립 Print 대조

원 PR과 동일한 HWP/HWPX 및 데스크톱 한컴 2020·2024 Hancom PDF Print를 사용한다. 입력·PDF SHA 및 실제 제품 빌드 확인은 공통 기록을 참조한다.

| 입력 | backend | 원 PR 최저(%) | 최신 devel 최저(%) | 최종 후보 최저(%) | 전쪽 TSV |
| --- | --- | ---: | ---: | ---: | --- |
| anchor_ladder | native | 100.00 | 100.00 | 100.00 | [TSV](../assets/integration_20261219_10519_10532/pr10530/anchor_ladder/native/silhouette.tsv) |
| anchor_ladder | wasm | 100.00 | 100.00 | 100.00 | [TSV](../assets/integration_20261219_10519_10532/pr10530/anchor_ladder/wasm/silhouette.tsv) |
| pps_design_eval_guideline_comparison | native | 98.21 | 98.22 | 98.22 | [TSV](../assets/integration_20261219_10519_10532/pr10530/pps_design_eval_guideline_comparison/native/silhouette.tsv) |
| pps_design_eval_guideline_comparison | wasm | 98.23 | 98.23 | 98.23 | [TSV](../assets/integration_20261219_10519_10532/pr10530/pps_design_eval_guideline_comparison/wasm/silhouette.tsv) |

## 원 PR 대비 검사 및 직접 판독

원 PR의 게시 자료와 Mac 후보를 비교했을 때 pps 문서 Native 4·18·19·24·25쪽에 0.01~0.02%p 차이가 있었다. 원 head와 통합 후보를 동일 Linux 환경에서 원본·독립 Print·글꼴 공급 및 96 DPI로 다시 비교했고 Native 전체 40쪽의 PNG 해시와 모든 raw 점수가 동일했다. 기존 WASM 공개 전쪽 TSV와 최종 WASM 40쪽은 하락 0쪽으로 그 비교 결과를 재사용했다. [동일 환경 전쪽 검증](../assets/integration_20261219_10519_10532/pr10530/original-head-control/comparison.json).

실제 Studio의 anchor ladder는 CanvasKit/Canvas2D에서 확인했다. pps 문서는 양쪽 source가 산돌고딕 L 미설치로 Canvas2D를 선택했으며 같은 조건의 screen/print PNG가 동일하다. [실제 backend 기록](../assets/integration_20261219_10519_10532/studio/actual-backend-comparison.json).

## 접수·적용 기록

[원 head와 체리픽 SHA 매핑](../assets/integration_20261219_10519_10532/cherry-pick-map.json). 리뷰어 jangster77 지정 및 충돌 없는 체리픽 완료.

## 병합 후 처리

통합 병합 SHA와 CI를 확인한 뒤 각 원 PR의 검토 결과 및 고정 raw 이미지를 존댓말 코멘트에 기록한다.
