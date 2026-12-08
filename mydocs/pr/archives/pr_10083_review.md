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
