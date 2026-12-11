# PR #10128 재검토

## 최종 판정

**승인.** 요청한 #10123 보정이 새 head에 포함됐다. 원본과 HWP 재저장본에서 Native와 최적화 브라우저 WASM의 1쪽 출력을 확인했다. 보호 문서 전쪽 대조에서 새 하락·누락은 0건이다. 작업지시자가 이번 네 PR의 기존 보호값 차이와 원 커밋 병합·후속 처리를 승인했다. [공통 보호 문서 대조](pr_10123_review.md#보호-문서-대조) [메인테이너 보완 요청](https://github.com/edwardkim/rhwp/pull/10128#issuecomment-7549724079) · [기여자 응답](https://github.com/edwardkim/rhwp/pull/10128#issuecomment-7577319489)

## 확인 결과

- 작성자 planet6897, 리뷰어 `edwardkim`, 원 head `3864292f8eca7c1039a0e1d640e8657b567dad28`. 원 head에 #10123 `b62591fa72`가 포함돼 있음을 Git 커밋 이력으로 확인했다. 최신 devel `eff4f9b5ee` 기준 충돌 0건이다. [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48486942128)
- 저장 줄이 없는 한 줄 문단에서 문단 기준 그림이 글줄 아래에 오는 경우, 문단 원점과 그림의 세로 오프셋을 공통 프레임으로 전달한다. 저장 줄이 있는 문단과 여러 줄의 별도 경로를 검토했다.
- 원본 HWP `3d3bf0eda72b…` 및 한컴 2020 Print PDF의 바이트와 출처를 확인했다. 같은 입력의 최신 devel은 2쪽, 병합 검증 커밋 `2ca0f83cd3`과 한컴은 1쪽이었다.
- 원본과 `convert --verify --verify-pages`로 재저장한 HWP의 Native 일치율은 모두 99.68%였다. 재열기 뒤 1쪽과 문서 IR 일치를 확인했다.
- 최적화 브라우저 WASM에서 원본·재저장본 모두 1쪽 99.67%였다. 같은 입력의 최신 devel 브라우저는 2쪽으로 출력했다.
- 원 head CI에서 기본 회귀 Archive A–E와 Native Skia 광범위 회귀가 모두 성공했다. 집중 검사 1건에서 글줄 원점과 그림의 세로 오프셋 및 칸 안에 들어오는 높이를 확인했다.

## 병합 및 후속 처리

- 원 PR [10128](https://github.com/edwardkim/rhwp/pull/10128)의 승인 리뷰는 원 커밋 `3864292f8eca7c1039a0e1d640e8657b567dad28`에 제출했다. 병합 직전 `devel`은 `d8e8b69d7de8f5fc1f383eab0f85c38995a6f38d`였다.
- 일반 병합 결과는 [`04435dd3f3`](https://github.com/edwardkim/rhwp/commit/04435dd3f3d73f7273408cc6bc2a558c2b2eac80)이며 로컬에서 시뮬레이션한 트리 `4634dbe5247a0d96ba17211b7816aec8f584ef0d`와 일치했다. [네 PR의 검증 근거](../assets/planet6897-20261211/README.md)
- 연결 이슈 [#10124](https://github.com/edwardkim/rhwp/issues/10124)는 병합 후 GitHub에서 완료로 닫힌 상태를 확인했다.

## Merge 후 contributor PR comment 계획

글줄과 자리 차지 그림이 같은 문단 원점을 쓰면서, 한컴처럼 한 쪽에 배치되는 것을 확인했습니다. 원본과 HWP 재저장본은 모두 한 쪽이며, Native 99.68%·WASM 99.67%였습니다. 저장·재열기 검증도 통과했습니다. 원 PR에는 병합 SHA와 정확한 head의 필수 CI, 집중 검사 1건의 결과를 적는다. 제출 비교 그림은 이 원 PR의 병합 커밋에서 review 및 overlay를 함께 연결한다. 연결 이슈에는 해결 근거와 같은 비교 자료를 게시한다.
