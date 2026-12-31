# PR #11194 검토 — 문서 #644의 병합 칸·수식과 그림 테두리

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [e110b90fef](https://github.com/edwardkim/rhwp/commit/e110b90fef31370f67a48ad235d6389bb88d45e6)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11194](https://github.com/edwardkim/rhwp/pull/11194) · @planet6897 · 검토자 jangster77
- 원본 `2fa66ee3601b4663cbaf0f34f5d14d2397d61016` · 통합 기준 `ba1e572b33`
- 적용 순서 1/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `125ee29cfa, e22ad89b07, a8e1826792, 5299f3e91c, ed3e861572`

## 변경과 검토 범위

병합 칸의 줄 높이, 수식의 첨자와 그림 테두리 위치를 인쇄본과 대조했다. 13쪽은 Chrome 가속 시 96.92%, 소프트웨어 경로에서 98.04%였다. 0.16px 두께의 아랫변이 두 행에 거의 반씩 나뉘었다. 인쇄 경로의 단색 그림 테두리만 장치 화소와의 교차 면적대로 채우고 브라우저에서 다시 검사했다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| plan | 88 | 98.05% (13쪽) | 98.04% (13쪽) | [native 13쪽](../assets/integration_11194_11220_20261231/panels/11194/plan/native/review_013.png) · [wasm 13쪽](../assets/integration_11194_11220_20261231/panels/11194/plan/wasm/review_013.png) |

## 시각 증적과 남은 차이

전쪽 176행에서 제출 수치보다 낮게 표시된 행은 5개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 8건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 0개다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

plan 4,6,13,15쪽
