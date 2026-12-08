# PR #10068 검토 — HWPX 누름틀 안내문과 시작·끝 표시 보존

[원 PR #10068](https://github.com/edwardkim/rhwp/pull/10068) · semanticist21

- 원 head `5d0966cf3c76461cc79537d2130867b4c386160d`
- 통합 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 체리픽 `f988f65ef7b603e7290c2fb962b880adc3858e16`

## 최종 판정

**승인**

## 주장과 검증

- 안내문을 복원하면서 길어진 저장 위치와 문단의 IR 위치를 같은 축으로 비교한다.
- 합성 HWPX에서 미기입 누름틀 3개의 본문·안내문과 순서가 두 차례 저장 후 동일했다.

[누름틀 XML 순서와 반복 저장](../assets/integration_20261208_numbering_studio_desk/10068/roundtrip.json)

[통합 검증 기록](../assets/integration_20261208_numbering_studio_desk/README.md)

## Merge 후 contributor PR comment 계획

누름틀 안내문을 복원할 때의 위치 차이를 찾아 고쳐 주셔서 감사합니다.

원 PR head `5d0966cf3c76461cc79537d2130867b4c386160d`를 검토했습니다. 판정은 **승인**입니다.

미기입 누름틀 세 개가 같은 문단에 있는 HWPX에서 두 차례 저장·재열기를 실행했습니다. 본문과 안내문, 세 누름틀의 시작·끝 순서를 확인했습니다.

[XML 순서 검증](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10068/roundtrip.json)

통합 후보의 GitHub CI와 로컬 전체 회귀 14,814건 및 Native Skia 4,251건이 통과했습니다. [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48073184503)

통합 PR [#10091](https://github.com/edwardkim/rhwp/pull/10091)에서 검증 후 반영했습니다. [10068 검토 기록](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/archives/pr_10068_review.md)
