# PR #10527 리뷰 — 구형 HWP 괘선 문자 해석

## 최종 판정

**승인.** #10524의 구형 HWP 괘선 문자 해석 개선 범위에 대한 동일 조건 대조를 완료했다.

## 접수 정보

- 원 PR [#10527](https://github.com/edwardkim/rhwp/pull/10527), planet6897, head `2e14a8f8e6a06c30847e76fae7a525c2b15c76b6`.
- 최신 통합 base `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`. 체리픽 병합 충돌 없음.

## 변경 및 검토 범위

5.0.1.6 전후 A812/A814/A815/A816/A818/A819/A81B의 원본 괘선 코드와 소유 범위. #10524 해결, 교원평가 보고서의 별도 기존 문제 유지.

## 독립 Print 대조

원 PR과 동일한 HWP/HWPX 및 데스크톱 한컴 2020·2024 Hancom PDF Print를 사용한다. 입력·PDF SHA 및 실제 제품 빌드 확인은 공통 기록을 참조한다.

| 입력 | backend | 원 PR 최저(%) | 최신 devel 최저(%) | 최종 후보 최저(%) | 전쪽 TSV |
| --- | --- | ---: | ---: | ---: | --- |
| teacher-eval-survey-full40 | native | 95.69 | 96.59 | 96.59 | [TSV](../assets/integration_20261219_10519_10532/pr10527/teacher-eval-survey-full40/native/silhouette.tsv) |
| teacher-eval-survey-full40 | wasm | 95.72 | 95.41 | 95.41 | [TSV](../assets/integration_20261219_10519_10532/pr10527/teacher-eval-survey-full40/wasm/silhouette.tsv) |
| teacher-eval-survey-table-p19 | native | 99.10 | 99.47 | 99.47 | [TSV](../assets/integration_20261219_10519_10532/pr10527/teacher-eval-survey-table-p19/native/silhouette.tsv) |
| teacher-eval-survey-table-p19 | wasm | 99.10 | 98.60 | 99.11 | [TSV](../assets/integration_20261219_10519_10532/pr10527/teacher-eval-survey-table-p19/wasm/silhouette.tsv) |
| legacy-symbols-v5.0.1.5 | native | 100.00 | 100.00 | 100.00 | [TSV](../assets/integration_20261219_10519_10532/pr10527/legacy-symbols-v5.0.1.5/native/silhouette.tsv) |
| legacy-symbols-v5.0.1.5 | wasm | 100.00 | 100.00 | 100.00 | [TSV](../assets/integration_20261219_10519_10532/pr10527/legacy-symbols-v5.0.1.5/wasm/silhouette.tsv) |
| legacy-symbols-v5.0.1.6 | native | 99.70 | 99.70 | 99.70 | [TSV](../assets/integration_20261219_10519_10532/pr10527/legacy-symbols-v5.0.1.6/native/silhouette.tsv) |
| legacy-symbols-v5.0.1.6 | wasm | 99.67 | 99.67 | 99.67 | [TSV](../assets/integration_20261219_10519_10532/pr10527/legacy-symbols-v5.0.1.6/wasm/silhouette.tsv) |

## 원 PR 대비 검사 및 직접 판독

Mac의 제출 TSV 일부 차이를 원 PR head 및 최종 후보의 동일 Linux 호스트에서 다시 확인했다. Native/fresh WASM 90쪽 전부 PNG SHA와 raw 두 자리 값이 동일했고 하락은 0쪽이다. [전쪽 비교 기록](../assets/integration_20261219_10519_10532/pr10527/original-head-control/comparison.json). 최초 Chromium 시작 타임아웃은 해당 WASM 원본만 재실행해 전체 45쪽 증적을 확보했다.

추가 글꼴 공급 검증에서 가는각진제목체와 한양견고딕 원본을 함께 공급해 교원평가 40쪽의 19~26·29~35쪽은 두 backend 모두 100.00%에 도달했다. 별도 2·38쪽의 기존 글꼴·레이아웃 차이는 동일 조건 최신 devel과 같으며 원 PR의 별도 #10506·#10507·#10515 범위에 있다. [원본 글꼴 포함 동일 조건 대조](../assets/integration_20261219_10519_10532/pr10527/exact-font-check/comparison.json).

실제 Studio의 동일 글꼴 추가 전에는 양쪽 모두 두 글꼴 미공급으로 Canvas2D 전환했고, 추가 후에는 양쪽 모두 실제 CanvasKit을 선택하지만 한양신명조 family 준비 오류로 완전 출력을 완료하지 못했다. 기존 source에서도 같은 실패를 확인했다. [실제 backend 비교](../assets/integration_20261219_10519_10532/studio/actual-backend-comparison.json).

## 접수·적용 기록

[원 head와 체리픽 SHA 매핑](../assets/integration_20261219_10519_10532/cherry-pick-map.json). 리뷰어 jangster77 지정 및 충돌 없는 체리픽 완료.

## 병합 후 처리

통합 병합 SHA와 CI를 확인한 뒤 각 원 PR의 검토 결과 및 고정 raw 이미지를 존댓말 코멘트에 기록한다.
