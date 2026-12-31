# PR #11224 검토 — 편집 직후와 저장·재열기 뒤의 쪽 나눔

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.**

보정 담당은 jangster77이다. 통합 적용 커밋 [a4f8d520e9](https://github.com/edwardkim/rhwp/commit/a4f8d520e94afa7ed7f89308e8239701f40a11a2), [d6e4482434](https://github.com/edwardkim/rhwp/commit/d6e44824349d8e4f6cc84bd55f100750a1903a7d)을 기준으로 검토했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246) · [통합 검토와 CI](pr_11246_review.md)

## 접수 정보

- [원 PR #11224](https://github.com/edwardkim/rhwp/pull/11224) · @turbobit · 검토자 jangster77
- 원본 `ac0e6879c7f0af6a720455a07c36a40d0154c59d` · 통합 기준 `ba1e572b33`
- 적용 순서 8/8 · 원 PR head CI 성공 · [원본과 체리픽 대응표](../assets/integration_11194_11220_20261231/picks.tsv)
- #11224는 앞서 적용한 일곱 건과의 충돌 5곳을 두 커밋에서 해결했다.
- 적용 커밋 `a4f8d520e9, 6f0eefe5a3, 310a0cf495, 193a96625b, 098add3a65, d6e4482434, b1c4101efd`

## 변경과 검토 범위

먼저 적용한 7개 PR과 충돌한 코드에서 이동한 쪽 시작의 저장 조건과 표 배치 조건을 함께 보존했다. [작성자가 확인한 다섯 조건](https://github.com/edwardkim/rhwp/pull/11224#issuecomment-8244561485)과 대조했다. 실제 WASM에서 표 삽입 6건 중 기준판 5건은 저장·재열기 뒤 쪽수가 달랐다. 통합판은 6건 모두 기대 쪽수와 일치했다. 원 PR이 별도로 밝힌 #11196·#11108의 쪽수 차이와 #11210·#11211은 이번 종료 범위에서 제외한다.

## 검증 입력과 결과

[입력과 기준 PDF](../assets/integration_11194_11220_20261231/inputs.tsv) · [쪽별 비교](../assets/integration_11194_11220_20261231/scores.tsv) · [통합 검증](../assets/integration_11194_11220_20261231/README.md)

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| inserted-block-page-start | 2 | 100.00% (1쪽) | 100.00% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11224/inserted-block-page-start/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11224/inserted-block-page-start/wasm/review_001.png) |
| page-top-spacing-after-edit | 8 | 100.00% (1쪽) | 100.00% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11224/page-top-spacing-after-edit/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11224/page-top-spacing-after-edit/wasm/review_001.png) |
| table-in-indented-blank-line | 2 | 100.00% (1쪽) | 100.00% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11224/table-in-indented-blank-line/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11224/table-in-indented-blank-line/wasm/review_001.png) |
| section_top_spacing | 8 | 100.00% (1쪽) | 100.00% (1쪽) | [native 1쪽](../assets/integration_11194_11220_20261231/panels/11224/section_top_spacing/native/review_001.png) · [wasm 1쪽](../assets/integration_11194_11220_20261231/panels/11224/section_top_spacing/wasm/review_001.png) |

## 시각 증적과 남은 차이

전쪽 40행에서 제출 수치보다 낮게 표시된 행은 0개다. 같은 환경에서 원 head를 새로 빌드해 대조했을 때 낮은 행은 0개다. [조건별 재측정 기록](../assets/integration_11194_11220_20261231/scores.tsv)과 [실제 Studio 렌더러](../assets/integration_11194_11220_20261231/studio.tsv)를 구분했다. [편집과 재열기 6건의 대조](../assets/integration_11194_11220_20261231/edit.json)를 확인했다.

통합판에서 집중 회귀 225건을 통과했다. [전체 검사와 검증 한계](../assets/integration_11194_11220_20261231/README.md)와 [기준판 변경 이력](../assets/integration_11194_11220_20261231/reuse.md)을 함께 검토했다.

인쇄 비교의 생산 커밋은 `2d5bd6fc41`이다. 두 출력 경로의 전쪽을 같은 PDF와 대조했다. [pixel match와 visual_accuracy_proxy_percent](../assets/integration_11194_11220_20261231/panels/metrics.tsv) 및 [대표 쪽 그림과 해시](../assets/integration_11194_11220_20261231/panels/panels.tsv)와 [분석 기록](../../tech/investigations/integration_11194_11220_20261231/README.md)에 측정 조건을 남겼다.

비교 그림 16건의 pixel match와 visual_accuracy_proxy_percent는 [재계산 표](../assets/integration_11194_11220_20261231/panels/metrics.tsv)에 쪽별로 기록했다. 기준판보다 표시값이 낮은 행은 0개다. 원본 저장 줄과 개체 경계, 독립 인쇄본을 대조했다. 개별 문서명이나 쪽 번호로 작동을 달리하는 조건은 사용하지 않았다.

## Merge 후 contributor PR comment 계획

@turbobit 님께 통합 커밋과 검토 판정, 검증 범위, 보정 사유와 적용 SHA를 원 PR에 안내한다. 아래 공개 견본의 Native 및 WASM review와 overlay를 병합 SHA로 고정해 첨부한다.

inserted-block-page-start 1,2쪽 · page-top-spacing-after-edit 1,2쪽 · section_top_spacing 1,2쪽 · table-in-indented-blank-line 1,2쪽
