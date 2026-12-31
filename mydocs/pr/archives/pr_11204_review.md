# PR #11204 검토 — #11188~#11191의 쪽 나눔·각주·그림과 꺾은선 차트

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [66e3928a84](https://github.com/edwardkim/rhwp/commit/66e3928a84ec83d9dcb39d036bdd087cce45c060), [262a326864](https://github.com/edwardkim/rhwp/commit/262a3268646c5f240cd23c7fb36288a8a8c83c41), [aa4959285c](https://github.com/edwardkim/rhwp/commit/aa4959285cb1dd23a6d12354f04e898d8fb33943)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11204](https://github.com/edwardkim/rhwp/pull/11204) · @planet6897 · 검토자 jangster77
- 원본 `8b5b4dbdd11f1b8d491b5f3defed7220f4dbeaa2` · 통합 기준 `ba1e572b33`
- 적용 순서 3/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- 이 순서에서 앞선 변경과 텍스트 충돌 없이 적용했다.
- 적용 커밋 `4e239cae6b, 392b811499, cccd286c3b, 6955f6fac5, f8d2b79c9d, 042b762ffb`

## 변경과 검토 범위

제목이 한 줄로 줄었을 때 본문이 다음 쪽에서 당겨지는지, 각주 첫 줄과 링크 표식 문단의 높이, 메타파일 자르기와 축·범례를 확인했다. 전쪽 비교표의 줄 끝을 정리했다. 2쪽의 꺾은선 차트를 그리면서 두 모드가 Canvas2D로 전환돼 정적 차트만 허용했다. 재생 후 드러난 네모 숫자 1~4의 빈 칸은 단일 글자 겹치기 처리를 보완했다. 두 모드에서 숨은 Canvas2D와 미지원 연산은 모두 없었다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| moved-log-line-chart | 3 | 99.80% (2쪽) | 99.94% (2쪽) | [native 2쪽](../assets/integration_11194_11220_20261231/panels/11204/moved-log-line-chart/native/review_002.png) · [wasm 2쪽](../assets/integration_11194_11220_20261231/panels/11204/moved-log-line-chart/wasm/review_002.png) |
| link-mark-paragraph | 4 | 99.99% (3쪽) | 100.00% (1쪽) | [native 3쪽](../assets/integration_11194_11220_20261231/panels/11204/link-mark-paragraph/native/review_003.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11204/link-mark-paragraph/wasm/review_001.png) |
| footnote-first-line-spacing | 7 | 98.58% (5쪽) | 98.58% (5쪽) | [native 5쪽](../assets/integration_11194_11220_20261231/panels/11204/footnote-first-line-spacing/native/review_005.png) · [wasm 5쪽](../assets/integration_11194_11220_20261231/panels/11204/footnote-first-line-spacing/wasm/review_005.png) |
| title-shrinks-to-one-line | 17 | 98.62% (13쪽) | 98.59% (13쪽) | [native 13쪽](../assets/integration_11194_11220_20261231/panels/11204/title-shrinks-to-one-line/native/review_013.png) · [wasm 13쪽](../assets/integration_11194_11220_20261231/panels/11204/title-shrinks-to-one-line/wasm/review_013.png) |

## 시각 증적과 남은 차이

전쪽 62행에서 제출 수치보다 낮게 표시된 행은 4개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다. #11190은 장치 좌표의 클립, 반시계 부채꼴과 열린 꺾은선 묶음 회귀 3건을 모두 통과했다. [차트 2쪽](../assets/integration_11194_11220_20261231/integration-canvaskit-default.png)에서 눈금·범례와 네모 숫자를 확인했다. 기여자가 언급한 255쪽 전체 원본 및 외부 조사 집합의 수치는 독립 측정값에 포함하지 않았다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 17건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 0개다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@planet6897 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

title-shrinks-to-one-line 13,16쪽 · footnote-first-line-spacing 4,5쪽 · link-mark-paragraph 3쪽 · moved-log-line-chart 2쪽
