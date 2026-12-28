# PR #10975 검토 — 계산 결과를 본문·중첩 표의 실제 캐럿 칸에 입력

## 최종 판정

**메인터너 보정 후 수용 가능** — #10973 해결 범위의 로컬 검증 완료.

[cb285ef2a4](https://github.com/edwardkim/rhwp/commit/cb285ef2a49f62e7c8713216be9cbd888460dd18)에서 결과 문단의 글자 수를 글자 좌표로 적용했다. 개체까지 한 자리로 세는 캐럿 좌표로 해석해 맨 뒤 숫자 9가 남던 반례를 해소했다. [c5a2052435](https://github.com/edwardkim/rhwp/commit/c5a205243538a4971502635818c52b72b7f15e45)에서 블록 평균·곱 단축키가 범위를 먼저 해제하던 순서를 고쳤다. [f2623c2dcb](https://github.com/edwardkim/rhwp/commit/f2623c2dcbc4dcc86bb2f4ad0847fa4a4ef15287)에서 결과 칸만 보호된 경우도 합계·평균·곱의 기록을 막았다. 통합 후보의 원격 검사와 병합은 별도로 확인한다.

## 접수 정보

- [원 PR](https://github.com/edwardkim/rhwp/pull/10975) · @anthem82 · `task/10973-nested-table-formula` · Closes [#10973](https://github.com/edwardkim/rhwp/issues/10973)
- 착수 시 일반 PR, 리뷰어 미지정, 단독 병합 가능. jangster77을 지정하고 검토했다.
- GitHub 접수 기준 `184c850965972c15de82a46ee42c17d6eea30fbf` · 원 head `fb0cfd8dc07bb1a7e14b7cfaa7c314562963d37a` · [원 PR 필수 검사 통과](https://github.com/edwardkim/rhwp/actions/runs/52108035745/job/161133350113)
- 통합 기준 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` · 누적 순서 2번째 · 적용 [e0d9da18f8](https://github.com/edwardkim/rhwp/commit/e0d9da18f8f67c3f46a1dd4f95c900100d03df21) · Rust·WASM `f6c071c43d161d68b77876be982bd470f93eb013` · Studio `f6c071c43d161d68b77876be982bd470f93eb013`

## 변경과 검토 범위

기준판에서는 C1에서 합계를 계산할 때 A3에도 7이 기록됐다. 중첩 표를 셀 경로로 찾고, 결과를 쓸 칸을 계산한 뒤 그 칸만 기존 편집 명령으로 갱신한다.

원 PR을 단독 적용해도 충돌이 없다. 원 PR 사이에 필수 선행 관계는 없고 같은 브리지와 편집 명령 목록을 공유한다. 번호순 누적 결과는 병합 시뮬레이션의 트리와 일치했다.

## 검증 입력과 결과

`rhwp-studio/e2e/nested-table-formula.test.mjs`

nested_table_formula에서 안쪽 표의 가로·세로 합계, 결과 교체, 합친 칸과 잘못된 경로를 확인했다. Chrome에서 계산식과 블록 계산을 확인했다. 추가 WASM 검사에서 인라인 표 뒤의 19를 바꾸면 바깥 칸은 1000, 안쪽 칸은 7이 남는다. 본문과 중첩 표에서 10과 20의 합계 30, 평균 15, 곱 200을 확인했다. 결과 칸만 보호한 6가지 경우에는 값을 쓰지 않았다.

[편집기 검증](../assets/integration_10966_11004_20261228/browser/README.md) · [반복 저장](../assets/integration_10966_11004_20261228/roundtrip/README.md) · [보정 이유](../assets/integration_10966_11004_20261228/studio.md) · [로컬 검사](../assets/integration_10966_11004_20261228/local.md)

## 시각 증적과 남은 차이

편집 명령을 실행해야 차이가 나타나는 변경이다. 새로 만든 표의 상태와 실제 브라우저 입력을 판정 근거로 삼았다. 이 PR 자체에는 대조할 인쇄 TSV가 없다. [#11004의 조판 검증](../assets/integration_10966_11004_20261228/blank-pages/README.md)과 [#10994의 독립 인쇄 대조](../assets/integration_10966_11004_20261228/kli/README.md), [보호 문서 전쪽](../assets/integration_10966_11004_20261228/protected.tsv)에서 따로 검사했다.

결과는 기존 본문 표와 같이 글자로 저장한다. 계산식 필드와 합친 칸을 포함한 블록 계산은 검토 범위 밖이다.

## Merge 후 contributor PR comment 계획

병합 커밋과 통합 CI, 이 기록 및 브라우저 결과를 연결하고 보정이 필요했던 재현 조건과 수정 전후를 안내한다. 병합 후 관련 이슈 상태를 확인한다.
