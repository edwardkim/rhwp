# PR #10080 검토 — 외부에서 글을 줄인 HWPX의 줄 배열 회귀 검사

[원 PR #10080](https://github.com/edwardkim/rhwp/pull/10080) · realsigridjin

- 원 head `d28d8ac89e91db4253aef4711f86b804867d7079`
- 통합 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 체리픽 `2efcc43a5dad58f417735f8ebe0a13ea2f3f9d7e`

## 최종 판정

**승인**

## 주장과 검증

- 첫 기여 PR은 기존 저장 계약의 통합 회귀 검사를 추가한다.
- 합성 HWPX의 줄 위치 0·3·61 중 두 차례 저장 결과 모두 0·3을 보존했고 61을 제거했다.

[HWPX 반복 저장 결과](../assets/integration_20261208_numbering_studio_desk/10080/roundtrip.json)

[통합 검증 기록](../assets/integration_20261208_numbering_studio_desk/README.md)
