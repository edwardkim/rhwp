# PR #10088 검토 — Desk 문서 전환과 페이지 탐색의 일관성

[원 PR #10088](https://github.com/edwardkim/rhwp/pull/10088) · seo-rii

- 원 head `59a2f81fb200e7971e394c109c9350c6d4d29384`
- 통합 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 체리픽 `a23b28437a44bc62677a480a02c25f8dc8651f16`

## 최종 판정

**승인**

## 주장과 검증

- 쪽 캐시에 SVG와 전체 쪽수를 함께 보존하고 가장 최근 요청만 화면에 반영한다.
- 단위 회귀 2건과 Chromium에서 실제 rhwp SVG를 사용하는 검증을 통과했다.
- 9쪽 A → 2쪽 B → A에서 9쪽이 복원됐고, 늦게 도착한 A의 8쪽 응답 뒤에도 B의 2쪽이 유지됐다.
- 원 head의 GitHub CI 성공 후 리뷰어를 지정했다.

[브라우저 상태 기록](../assets/integration_20261208_numbering_studio_desk/10088/desk-browser.json) · [B 문서 2쪽 캡처](../assets/integration_20261208_numbering_studio_desk/10088/page2-current-document.png)

같은 Chromium·rhwp SVG에서 기준 뷰어만 적용한 대조군은 A를 다시 연 뒤 2쪽을 표시했다.
이 PR의 단위 테스트는 Tauri UI의 응답 순번을 제어하고, Chromium 검사는 실제 뷰어와 CLI를 연결했다.

[통합 검증 기록](../assets/integration_20261208_numbering_studio_desk/README.md)

## Merge 후 contributor PR comment 계획

Desk의 문서 전환과 쪽 탐색을 고쳐 주셔서 감사합니다.

원 PR head `59a2f81fb200e7971e394c109c9350c6d4d29384`를 검토했습니다. 판정은 **승인**입니다.

Chromium에서 Desk 뷰어와 실제 rhwp CLI SVG를 연결했습니다. 9쪽 문서 A를 다시 열면 9쪽이 복원됐고, A의 8쪽 응답이 늦게 도착해도 B의 2쪽이 그대로 유지됐습니다.

[브라우저 상태 검증](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10088/desk-browser.json)

![Desk에서 문서 B의 2쪽 유지](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10088/page2-current-document.png)

통합 후보의 GitHub CI와 로컬 전체 회귀 14,814건 및 Native Skia 4,251건이 통과했습니다. [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48073184503)

통합 PR [#10091](https://github.com/edwardkim/rhwp/pull/10091)에서 검증 후 반영했습니다. [10088 검토 기록](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/archives/pr_10088_review.md)
