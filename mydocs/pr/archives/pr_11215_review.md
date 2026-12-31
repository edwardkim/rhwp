# PR #11215 검토 — 쪽 번호·병합 행·중첩 표·짧은 용지의 인쇄

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [f3643f1645](https://github.com/edwardkim/rhwp/commit/f3643f16455755b9c5c291984f831a07c495871f)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11215](https://github.com/edwardkim/rhwp/pull/11215) · @planet6897 · 검토자 jangster77
- 원본 `833435282adcdb4718e0d075e0fe1f4290f02946` · 통합 기준 `ba1e572b33`
- 적용 순서 5/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `b21498288a, 1f13f26228, a29af54fc6, 0e456f8b36, d7d5c535ea, 81885c8b10, 5482b7703e, d00b2d7cff, d0fcbfd0c9`

## 변경과 검토 범위

새 쪽 번호, 병합 행과 표 안의 표가 다음 쪽으로 이동할 조건을 대조했다. 문서 #727의 용지는 폭만 A4와 같고 높이가 짧다. 47쪽의 그림이 인쇄본보다 한 행 적어 매체 높이 선택을 보정했다. 31쪽은 그림에서 달라진 27,237픽셀이 모두 인쇄본과 일치했다. 미일치 위치와 개수는 그대로이고 실루엣 합집합만 2,113픽셀 줄었다. 같은 환경의 원본 대비 Native 99.92→99.91%, WASM 99.76→99.75%다. 글머리 기호 두 곳에 남은 차이는 별도 기록했다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| upgrade | 81 | 99.51% (2쪽) | 99.03% (6쪽) | [native 2쪽](../assets/integration_11194_11220_20261231/panels/11215/upgrade/native/review_002.png) · [wasm 6쪽](../assets/integration_11194_11220_20261231/panels/11215/upgrade/wasm/review_006.png) |
| cosmetics | 32 | 99.88% (2쪽) | 99.92% (2쪽) | [native 2쪽](../assets/integration_11194_11220_20261231/panels/11215/cosmetics/native/review_002.png) · [wasm 2쪽](../assets/integration_11194_11220_20261231/panels/11215/cosmetics/wasm/review_002.png) |
| quota | 63 | 98.41% (63쪽) | 98.41% (63쪽) | [native 63쪽](../assets/integration_11194_11220_20261231/panels/11215/quota/native/review_063.png) · [wasm 63쪽](../assets/integration_11194_11220_20261231/panels/11215/quota/wasm/review_063.png) |
| cost | 194 | 98.66% (151쪽) | 98.66% (151쪽) | [native 151쪽](../assets/integration_11194_11220_20261231/panels/11215/cost/native/review_151.png) · [wasm 151쪽](../assets/integration_11194_11220_20261231/panels/11215/cost/wasm/review_151.png) |
| study | 209 | 98.90% (204쪽) | 98.23% (12쪽) | [native 204쪽](../assets/integration_11194_11220_20261231/panels/11215/study/native/review_204.png) · [wasm 12쪽](../assets/integration_11194_11220_20261231/panels/11215/study/wasm/review_012.png) |

## 시각 증적과 남은 차이

전쪽 1158행에서 제출 수치보다 낮게 표시된 행은 153개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 2개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다. [31쪽 화소 대조](../assets/integration_11194_11220_20261231/upgrade31.json)에 차이 영역과 마스크 해시를 기록했다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 50건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 2개다. 모두 같은 환경에서 재출력한 원 PR과 같다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

cosmetics 3,11,12,16쪽 · cost 82,168쪽 · quota 9,12,15쪽 · study 4,36,113쪽 · upgrade 3,7,31,47쪽
