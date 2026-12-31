# PR #11223 검토 — #11203의 표가 지나간 쪽 경계

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [2d5bd6fc41](https://github.com/edwardkim/rhwp/commit/2d5bd6fc4127c7e92c62e4734fad8b2637677b1a)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11223](https://github.com/edwardkim/rhwp/pull/11223) · @planet6897 · 검토자 jangster77
- 원본 `c737978d7521862bc3204649e62283f1e77c9fb7` · 통합 기준 `ba1e572b33`
- 적용 순서 7/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `f599019947, 482b5b2824`

## 변경과 검토 범위

가이드라인 원본과 95·105 HU 변형본을 각각 27쪽씩 대조했다. 14쪽 끝 줄이 85·95 HU에서 넘어가고 105 HU에서는 남는지 확인했다. 원 PR의 14~15쪽 바깥인 105 HU 판 18쪽 이후에서 지난 쪽의 표 경계가 다시 적용됐다. 표 뒤 문단의 줄과 뒤따르는 행의 절단 기준을 함께 보정했다. 세 문서에 저장소 나눔고딕·나눔명조 각 세 굵기를 공급했다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| joint_research_guideline | 27 | 98.10% (6쪽) | 98.08% (6쪽) | [native 6쪽](../assets/integration_11194_11220_20261231/panels/11223/joint_research_guideline/native/review_006.png) · [wasm 6쪽](../assets/integration_11194_11220_20261231/panels/11223/joint_research_guideline/wasm/review_006.png) |
| joint_research_guideline-rest-95 | 27 | 98.10% (6쪽) | 98.08% (6쪽) | [native 6쪽](../assets/integration_11194_11220_20261231/panels/11223/joint_research_guideline-rest-95/native/review_006.png) · [wasm 6쪽](../assets/integration_11194_11220_20261231/panels/11223/joint_research_guideline-rest-95/wasm/review_006.png) |
| joint_research_guideline-rest-105 | 27 | 98.10% (6쪽) | 98.08% (6쪽) | [native 6쪽](../assets/integration_11194_11220_20261231/panels/11223/joint_research_guideline-rest-105/native/review_006.png) · [wasm 6쪽](../assets/integration_11194_11220_20261231/panels/11223/joint_research_guideline-rest-105/wasm/review_006.png) |

## 시각 증적과 남은 차이

전쪽 162행에서 제출 수치보다 낮게 표시된 행은 16개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 32건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 0개다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

joint_research_guideline 10,14,15,18쪽 · joint_research_guideline-rest-95 14,15쪽 · joint_research_guideline-rest-105 14,15,18,19,27쪽
