# PR #10083 검토 — Studio AI 편집 후 배치 검토

[원 PR #10083](https://github.com/edwardkim/rhwp/pull/10083) · seo-rii

- 원 head `3df27801d15c32f6b1f7902163d95a221426e7e3`
- 통합 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 체리픽 `d0c4555e81c361ede46bba0cedcd3eb53c5ee70c`, `82cbbe5e67f72db74ffb5fe34646b07c88cb59a0`, `6a204d8771d310147136b06a6157ea5243cc0bec`, `f8ca1bb103e22ca0cccff8ea07bc4e8f789666fc`

## 최종 판정

**메인터너 보정 후 승인**

## 주장과 검증

[메인터너 보정 원인](../assets/integration_20261208_numbering_studio_desk/10083/cause.md)

- AI 편집 결과의 새 경고를 계산하고, 동의와 제공자 이미지 지원을 확인한 뒤 최대 3쪽을 검토한다.
- 원 후보에서 1쪽의 기존 머리말 넘침이 2쪽에서 새로 발생한 넘침을 가렸다. 경고 식별에 실제 쪽을 포함하도록 보정하고 회귀를 추가했다.
- 보정 뒤 집중 검사 7건, Studio 및 editor·PDF 단위 묶음 2,865건을 통과했다. 건너뜀은 2건이다.

[쪽별 경고 보정](https://github.com/edwardkim/rhwp/commit/1a2e633f4ce4b53568c6d742359a492894d451a8)

Chromium에서 승인한 편집의 원문 보존, 짧은 편집의 자간 경고, 큰 편집의 PNG 검토 요청을 확인했다.
이미지 검토 요청에는 편집 도구나 이전 대화가 포함되지 않았다. 브라우저 테스트는 제공자 응답을 가로챘다.
[브라우저 검증 결과](../assets/integration_20261208_numbering_studio_desk/10083/browser-validation.json) · [결과 화면](../assets/integration_20261208_numbering_studio_desk/10083/layout-review-result.png)

[통합 검증 기록](../assets/integration_20261208_numbering_studio_desk/README.md)

## Merge 후 contributor PR comment 계획

Studio AI 편집 뒤 배치 검토를 추가해 주셔서 감사합니다.

원 PR head `3df27801d15c32f6b1f7902163d95a221426e7e3`를 검토했습니다. 판정은 **메인터너 보정 후 승인**입니다. 보정 커밋은 [`1a2e633f4c`](https://github.com/edwardkim/rhwp/commit/1a2e633f4ce4b53568c6d742359a492894d451a8)입니다.

검토 중 1쪽 머리말의 기존 넘침 때문에 2쪽에서 새로 생긴 넘침이 표시되지 않는 반례를 찾았습니다. 경고에 실제 쪽 번호를 포함하도록 메인터너 보정과 회귀 검사를 추가했습니다.

Chromium에서 승인된 본문 보존, 큰 편집의 실제 PNG 검토 요청, 좁은 자간 경고를 확인했습니다. 테스트에서는 제공자 응답을 가로챘습니다.

[보정 원인과 재현](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10083/cause.md) · [브라우저 검증](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10083/browser-validation.json)

![Studio AI 편집 후 배치 검토](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10083/layout-review-result.png)

통합 후보의 GitHub CI와 로컬 전체 회귀 14,814건 및 Native Skia 4,251건이 통과했습니다. [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48073184503)

통합 PR [#10091](https://github.com/edwardkim/rhwp/pull/10091)에서 검증 후 반영했습니다. [10083 검토 기록](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/archives/pr_10083_review.md)
