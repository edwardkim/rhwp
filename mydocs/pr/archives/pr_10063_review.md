# PR #10063 검토 — 개요 번호 정의 시작 번호와 1수준 시작 번호 분리

[원 PR #10063](https://github.com/edwardkim/rhwp/pull/10063) · semanticist21

- 원 head `8bf12387a9229615478872655bdacb9bf67f0163`
- 통합 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 체리픽 `7ec7e71f07bb84105bacf4a1de0962fcb3b0e3bc`

## 최종 판정

**승인**

## 주장과 검증

- 정의의 시작 번호 0은 이어 매기기를 의미하고, 1수준 값은 따로 저장한다.
- 시작 번호를 지정하지 않는 호출은 기존 1수준 값을 사용한다. 범위 밖과 문자열은 오류로 처리한다.

fresh WASM의 공개 번호 정의 API로 0·1·5·65535·생략을 설정했다. HWP·HWPX에서 재저장·재열기까지 20개 결과가 모두 기대값과 일치했다. 정의의 시작 번호와 1수준 시작 번호 3은 헤더 XML에서도 별도로 확인했다.

[번호 정의와 1수준 시작 번호 검증](../assets/integration_20261208_numbering_studio_desk/10063/roundtrip.json)

[통합 검증 기록](../assets/integration_20261208_numbering_studio_desk/README.md)

## Merge 후 contributor PR comment 계획

개요 번호의 정의 시작 번호와 1수준 시작 번호를 별도로 저장할 수 있게 해 주셔서 감사합니다.

원 PR head `8bf12387a9229615478872655bdacb9bf67f0163`를 검토했습니다. 판정은 **승인**입니다.

fresh WASM에서 공개 API로 시작 번호 0·1·5·65535와 생략을 검증했습니다. HWP·HWPX에서 두 차례 저장하고 열어도 정의 시작 번호와 1수준 값이 보존된 결과 20건을 확인했습니다.

[저장·재열기 검증](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10063/roundtrip.json)

통합 후보의 GitHub CI와 로컬 전체 회귀 14,814건 및 Native Skia 4,251건이 통과했습니다. [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48073184503)

통합 PR [#10091](https://github.com/edwardkim/rhwp/pull/10091)에서 검증 후 반영했습니다. [10063 검토 기록](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/archives/pr_10063_review.md)
