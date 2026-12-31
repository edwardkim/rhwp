# PR #11220 검토 — #11212~#11214의 병합 행·WMF·옛 수식

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [66e3928a84](https://github.com/edwardkim/rhwp/commit/66e3928a84ec83d9dcb39d036bdd087cce45c060), [6f5ba01e4e](https://github.com/edwardkim/rhwp/commit/6f5ba01e4e3902652f5ed26ccd3d57adb9f54411)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11220](https://github.com/edwardkim/rhwp/pull/11220) · @planet6897 · 검토자 jangster77
- 원본 `d00e719b20c9dee2e2b42833454e09934e35df2a` · 통합 기준 `ba1e572b33`
- 적용 순서 6/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `282f42c6d6, d6f84cbacd, 0fdf080be1, b95c29bfa2, f699b3dcaf`

## 변경과 검토 범위

병합 행 블록이 잘리는 지점과 다음 쪽 시작, WMF 자르기 구역 안팎의 그림, 옛 수식의 대괄호와 겹분수 배치를 대조했다. 원본 비교표의 열과 수치는 유지하고 줄 끝을 LF로 통일했다. 겹분수 2쪽의 대괄호와 등호가 설치된 HyhwpEQ에도 같은 Unicode 문자로 들어 있는지 확인하고, 원본 글꼴이 없을 때에 한해 화면에서 이 세 문자를 준비하도록 보정했다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| clip-record-wmf-crop | 1 | 100.00% (1쪽) | 100.00% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11220/clip-record-wmf-crop/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11220/clip-record-wmf-crop/wasm/review_001.png) |
| nested-bracket-fraction | 2 | 99.76% (2쪽) | 99.77% (2쪽) | [native 2쪽](../assets/integration_11194_11220_20261231/panels/11220/nested-bracket-fraction/native/review_002.png) · [wasm 2쪽](../assets/integration_11194_11220_20261231/panels/11220/nested-bracket-fraction/wasm/review_002.png) |
| split-merged-row-block | 4 | 99.05% (4쪽) | 99.02% (4쪽) | [native 4쪽](../assets/integration_11194_11220_20261231/panels/11220/split-merged-row-block/native/review_004.png) · [wasm 4쪽](../assets/integration_11194_11220_20261231/panels/11220/split-merged-row-block/wasm/review_004.png) |

## 시각 증적과 남은 차이

전쪽 14행에서 제출 수치보다 낮게 표시된 행은 3개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다. [겹분수 2쪽](../assets/integration_11194_11220_20261231/integration-fraction-canvaskit-default.png)에서 두 수식의 괄호·등호를 확인했다. 기여자가 언급한 255쪽 전체 원본 및 외부 조사 집합의 수치는 독립 측정값에 포함하지 않았다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 10건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 0개다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

split-merged-row-block 2,3쪽 · clip-record-wmf-crop 1쪽 · nested-bracket-fraction 2쪽
