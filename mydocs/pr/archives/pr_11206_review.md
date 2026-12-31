# PR #11206 검토 — 표 앞 제어 줄과 글상자의 줄바꿈

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [79983af54a](https://github.com/edwardkim/rhwp/commit/79983af54ab43b0da5c58314c63808e18a327bf1)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11206](https://github.com/edwardkim/rhwp/pull/11206) · @planet6897 · 검토자 jangster77
- 원본 `a5bc8cc76dafaad0930f365e28124e4d854ba852` · 통합 기준 `ba1e572b33`
- 적용 순서 4/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `fde88d76e6, c42a258c1b, 03c9bd534e, af16c9bfc2`

## 변경과 검토 범위

표지의 표 앞 제어 줄, 확대된 묶음 글상자의 저장 폭과 5G 자료의 19·32·63번 문단을 대조했다. 한글 2024 빌드 4225에서 영문 대체 환경의 보존 메트릭에 굵은 글자의 폭을 더하거나 줄 끝 공백 때문에 다시 줄을 나누는 조건을 보정했다. 이전 564 인쇄본도 별도 비교했다. 5쪽 최저 Native 99.82%, WASM 99.39%다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| spectrum | 5 | 99.19% (2쪽) | 99.12% (2쪽) | [native 2쪽](../assets/integration_11194_11220_20261231/panels/11206/spectrum/native/review_002.png) · [wasm 2쪽](../assets/integration_11194_11220_20261231/panels/11206/spectrum/wasm/review_002.png) |
| letterhead | 2 | 99.81% (1쪽) | 99.85% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11206/letterhead/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11206/letterhead/wasm/review_001.png) |
| animal | 2 | 99.90% (1쪽) | 99.87% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11206/animal/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11206/animal/wasm/review_001.png) |
| afterschool | 13 | 99.91% (3쪽) | 99.44% (3쪽) | [native 3쪽](../assets/integration_11194_11220_20261231/panels/11206/afterschool/native/review_003.png) · [wasm 3쪽](../assets/integration_11194_11220_20261231/panels/11206/afterschool/wasm/review_003.png) |
| pr-1674 | 35 | 99.32% (6쪽) | 99.35% (6쪽) | [native 6쪽](../assets/integration_11194_11220_20261231/panels/11206/pr-1674/native/review_006.png) · [wasm 6쪽](../assets/integration_11194_11220_20261231/panels/11206/pr-1674/wasm/review_006.png) |
| research-613 | 69 | 98.60% (29쪽) | 98.57% (29쪽) | [native 29쪽](../assets/integration_11194_11220_20261231/panels/11206/research-613/native/review_029.png) · [wasm 29쪽](../assets/integration_11194_11220_20261231/panels/11206/research-613/wasm/review_029.png) |

## 시각 증적과 남은 차이

전쪽 252행에서 제출 수치보다 낮게 표시된 행은 25개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 28건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 2개다. 모두 같은 환경에서 재출력한 원 PR과 같다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

afterschool 1쪽 · animal 1쪽 · letterhead 1쪽 · pr-1674 28쪽 · research-613 1,53쪽 · spectrum 1,2,3,4쪽
