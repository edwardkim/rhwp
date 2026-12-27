# PR #10983 검토 — 떠 있는 표를 다른 쪽으로 이동

## 최종 판정

**승인** — #10982 해결 범위의 로컬 검증 완료.

해당 기능은 기여자의 원 구현을 유지했다. 통합 후보의 원격 검사와 병합은 별도로 확인한다.

## 접수 정보

- [원 PR](https://github.com/edwardkim/rhwp/pull/10983) · @anthem82 · `task/10982-floating-table-page-drag` · Closes [#10982](https://github.com/edwardkim/rhwp/issues/10982)
- 착수 시 일반 PR, 리뷰어 미지정, 단독 병합 가능. jangster77을 지정하고 검토했다.
- GitHub 접수 기준 `184c850965972c15de82a46ee42c17d6eea30fbf` · 원 head `2d8a80976bae021143563897ff53b5b1b8353282` · [원 PR 필수 검사 통과](https://github.com/edwardkim/rhwp/actions/runs/52114429525/job/161154385536)
- 통합 기준 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` · 누적 순서 4번째 · 적용 [7261295721](https://github.com/edwardkim/rhwp/commit/7261295721b8dbc4379fc921571a4b04ce48e672) · Rust·WASM `f6c071c43d161d68b77876be982bd470f93eb013` · Studio `f6c071c43d161d68b77876be982bd470f93eb013`

## 변경과 검토 범위

기준판에서 둘째 쪽으로 끌어도 첫째 쪽에 머물렀다. 놓은 쪽에서 표를 고정할 문단을 다시 찾고 표의 위치, 속성 원본과 부속 기록을 함께 옮긴다. 기존 그림 이동용 API는 입력 검사를 유지한다.

원 PR을 단독 적용해도 충돌이 없다. 원 PR 사이에 필수 선행 관계는 없고 같은 브리지와 편집 명령 목록을 공유한다. 번호순 누적 결과는 병합 시뮬레이션의 트리와 일치했다.

## 검증 입력과 결과

`rhwp-studio/e2e/floating-table-page-drag.test.mjs`

Chrome에서 다른 쪽으로 표를 옮겼다. floating_table_relocation에서 표의 단일성·위치·셀 내용과 부속 기록, HWP·HWPX 저장 및 재열기, 잘못된 요청의 거절을 확인했다.

[편집기 검증](../assets/integration_10966_11004_20261228/browser/README.md) · [반복 저장](../assets/integration_10966_11004_20261228/roundtrip/README.md) · [보정 이유](../assets/integration_10966_11004_20261228/studio.md) · [로컬 검사](../assets/integration_10966_11004_20261228/local.md)

## 시각 증적과 남은 차이

편집 명령을 실행해야 차이가 나타나는 변경이다. 새로 만든 표의 상태와 실제 브라우저 입력을 판정 근거로 삼았다. 이 PR 자체에는 대조할 인쇄 TSV가 없다. [#11004의 조판 검증](../assets/integration_10966_11004_20261228/blank-pages/README.md)과 [#10994의 독립 인쇄 대조](../assets/integration_10966_11004_20261228/kli/README.md), [보호 문서 전쪽](../assets/integration_10966_11004_20261228/protected.tsv)에서 따로 검사했다.

같은 쪽에서의 기존 오프셋 처리와 안쪽 표를 다른 쪽으로 옮기는 기능은 범위 밖이다. #10966과 마우스 입력 코드를 공유하므로 글자처럼 취급하는 표의 복사도 함께 대조했다.

## Merge 후 contributor PR comment 계획

병합 커밋과 통합 CI, 이 기록 및 브라우저 결과를 연결하고 검증 범위와 유지한 원 구현을 안내한다. 병합 후 관련 이슈 상태를 확인한다.
