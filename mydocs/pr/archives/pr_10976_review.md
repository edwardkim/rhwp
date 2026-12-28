# PR #10976 검토 — 표 안쪽 가로선을 내용 높이까지 조절

## 최종 판정

**메인터너 보정 후 수용 가능** — #10974 해결 범위의 로컬 검증 완료.

[6b2317bac6](https://github.com/edwardkim/rhwp/commit/6b2317bac60d1b83250acf7b409797b941649024)에서 이전 병합 셀 범위 변경을 반영하고 중첩 표에서 입력기 활성화와 스크롤 완료를 기다리도록 인접 E2E 두 건을 보정했다. 제품의 높이 계산은 원 변경을 유지했다. 통합 후보의 원격 검사와 병합은 별도로 확인한다.

## 접수 정보

- [원 PR](https://github.com/edwardkim/rhwp/pull/10976) · @anthem82 · `task/10974-row-line-drag` · Closes [#10974](https://github.com/edwardkim/rhwp/issues/10974)
- 착수 시 일반 PR, 리뷰어 미지정, 단독 병합 가능. jangster77을 지정하고 검토했다.
- GitHub 접수 기준 `184c850965972c15de82a46ee42c17d6eea30fbf` · 원 head `4770df01697bcc60f3f34d4ad39ae0909f099389` · [원 PR 필수 검사 통과](https://github.com/edwardkim/rhwp/actions/runs/52108075701/job/161133196418)
- 통합 기준 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` · 누적 순서 3번째 · 적용 [59719dc54c](https://github.com/edwardkim/rhwp/commit/59719dc54c2682396a23977c9e3329feb51313a5) · Rust·WASM `f6c071c43d161d68b77876be982bd470f93eb013` · Studio `f6c071c43d161d68b77876be982bd470f93eb013`

## 변경과 검토 범위

기준판에서 글이 꽉 찬 줄을 위로 20px 끌면 이웃 줄이 2,003 HU에서 3,563 HU로 커졌다. 본문 표와 중첩 표에 기존 moveTableCellEdgeByPath를 사용해 이웃한 두 줄의 높이 합을 유지한다.

원 PR을 단독 적용해도 충돌이 없다. 원 PR 사이에 필수 선행 관계는 없고 같은 브리지와 편집 명령 목록을 공유한다. 번호순 누적 결과는 병합 시뮬레이션의 트리와 일치했다.

## 검증 입력과 결과

`rhwp-studio/e2e/row-line-drag-content-floor.test.mjs`

Chrome에서 내용이 찬 줄의 양쪽 경계, 여유 높이, 이동이 없을 때의 기록과 되돌리기를 검사했다. 병합 셀 선택에서 앵커 행 1~2와 실제 선택 행 0~2를 따로 검사하고 표 가장자리 정렬도 유지되는지 확인했다.

[편집기 검증](../assets/integration_10966_11004_20261228/browser/README.md) · [반복 저장](../assets/integration_10966_11004_20261228/roundtrip/README.md) · [보정 이유](../assets/integration_10966_11004_20261228/studio.md) · [로컬 검사](../assets/integration_10966_11004_20261228/local.md)

## 시각 증적과 남은 차이

편집 명령을 실행해야 차이가 나타나는 변경이다. 새로 만든 표의 상태와 실제 브라우저 입력을 판정 근거로 삼았다. 이 PR 자체에는 대조할 인쇄 TSV가 없다. [#11004의 조판 검증](../assets/integration_10966_11004_20261228/blank-pages/README.md)과 [#10994의 독립 인쇄 대조](../assets/integration_10966_11004_20261228/kli/README.md), [보호 문서 전쪽](../assets/integration_10966_11004_20261228/protected.tsv)에서 따로 검사했다.

표 맨 아래 선과 세로선은 기존 경로다. 기여자의 한글 자동화 실측과 이번 Chrome 재현을 구분했다.

## Merge 후 contributor PR comment 계획

병합 커밋과 통합 CI, 이 기록 및 브라우저 결과를 연결하고 보정이 필요했던 재현 조건과 수정 전후를 안내한다. 병합 후 관련 이슈 상태를 확인한다.
