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
