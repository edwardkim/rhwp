# PR #11202 검토 — #11172·#11175의 쪽 경계와 줄·기호 위치

## 최종 판정

**수용 가능 — 아래 검토 범위 검증 완료.**

원 PR 코드를 그대로 적용했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11202](https://github.com/edwardkim/rhwp/pull/11202) · @planet6897 · 검토자 jangster77
- 원본 `19053327e8fbc4e53dc86313634af027940bd4ab` · 통합 기준 `ba1e572b33`
- 적용 순서 2/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `4d76d0930f, 157b1cf6c6`

## 변경과 검토 범위

저장 위치가 남은 쪽 경계, 단 구역의 끝 줄, 병합 행 높이와 기호 뒤 문장부호를 확인했다. 주파수 분배표 Native 72·74쪽은 비교 환경에서 HCI Poppy 공급을 맞추기 전 97.97%였다. 원 글꼴 메트릭을 유지하고 같은 글꼴을 비교 양쪽에 적용했다. 이 설정은 검증용이다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| drone_roadmap_briefing | 14 | 98.92% (14쪽) | 98.96% (14쪽) | [native 14쪽](../assets/integration_11194_11220_20261231/panels/11202/drone_roadmap_briefing/native/review_014.png) · [wasm 14쪽](../assets/integration_11194_11220_20261231/panels/11202/drone_roadmap_briefing/wasm/review_014.png) |
| frequency_allocation_table | 290 | 98.13% (259쪽) | 98.14% (259쪽) | [native 259쪽](../assets/integration_11194_11220_20261231/panels/11202/frequency_allocation_table/native/review_259.png) · [wasm 259쪽](../assets/integration_11194_11220_20261231/panels/11202/frequency_allocation_table/wasm/review_259.png) |

## 시각 증적과 남은 차이

전쪽 608행에서 제출 수치보다 낮게 표시된 행은 361개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 22건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 6개다. 모두 같은 환경에서 재출력한 원 PR과 같다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 검증용 글꼴 설정과 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

drone_roadmap_briefing 7,8,14쪽 · frequency_allocation_table 8,72,74,158,159,276쪽
