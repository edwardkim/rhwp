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

## Merge 후 contributor PR comment 계획

rhwp에 첫 기여를 보내주셔서 감사합니다. 외부에서 HWPX 글만 줄였을 때의 저장 계약을 회귀 검사로 추가해 주셨습니다.

원 PR head `d28d8ac89e91db4253aef4711f86b804867d7079`를 검토했습니다. 판정은 **승인**입니다.

합성 입력의 줄 위치 0·3·61로 HWPX를 두 차례 저장하고 다시 열었습니다. 두 결과 모두 0·3을 보존했고 문단 길이를 넘는 61만 제거했습니다.

[두 차례 저장·재열기 결과](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10080/roundtrip.json)

통합 후보의 GitHub CI와 로컬 전체 회귀 14,814건 및 Native Skia 4,251건이 통과했습니다. [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48073184503)

통합 PR [#10091](https://github.com/edwardkim/rhwp/pull/10091)에서 검증 후 반영했습니다. [10080 검토 기록](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/archives/pr_10080_review.md)
