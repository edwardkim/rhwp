# PR #10992 검토 — 한컴 문서 모델을 표 칸 안에 서식과 함께 붙여넣기

## 최종 판정

**메인터너 보정 후 수용 가능** — #7944 표 칸 붙여넣기 범위의 로컬 검증 완료.

[58267be79c](https://github.com/edwardkim/rhwp/commit/58267be79c7e7462bb954ec3ba3badf68145a9b2)에서 표 단독 판정 때 생기는 예외를 HTML로 복귀시켰다. [59e1e60a3a](https://github.com/edwardkim/rhwp/commit/59e1e60a3a01350a127a78b0651b3b965640be72)에서 잘못된 논리 캐럿을 서식 이식 전에 거절했다. 서식 수가 7에서 9로 바뀌던 본문·중첩 칸 모두 거절 전후 저장한 HWPX의 서식 XML이 동일했다. [5d2df3248f](https://github.com/edwardkim/rhwp/commit/5d2df3248f540dc83f0ae91f20325885133c90ff)에서 첫 문단조차 없는 모델을 편집 명령 실행 전에 배제해 선택 영역에 HTML을 붙일 수 있도록 했다. 통합 후보의 원격 검사와 병합은 별도로 확인한다.

## 접수 정보

- [원 PR](https://github.com/edwardkim/rhwp/pull/10992) · @anthem82 · `task/7944-model-paste-in-cell` · Refs [#7944](https://github.com/edwardkim/rhwp/issues/7944)
- 착수 시 일반 PR, 리뷰어 미지정, 단독 병합 가능. jangster77을 지정하고 검토했다.
- GitHub 접수 기준 `dd9e1410c2fe4d47f6f7d981c2e01a0a9ec87570` · 원 head `44923c80494bc647522b9dade2e46112e369413f` · [원 PR 필수 검사 통과](https://github.com/edwardkim/rhwp/actions/runs/52129559712/job/161205127366)
- 통합 기준 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` · 누적 순서 5번째 · 적용 [ad51ac05d4](https://github.com/edwardkim/rhwp/commit/ad51ac05d44dc2aae8a39d21310da94a5d65e208) · Rust·WASM `f6c071c43d161d68b77876be982bd470f93eb013` · Studio `f6c071c43d161d68b77876be982bd470f93eb013`

## 변경과 검토 범위

기준판에서는 칸 안에 붙이면 함께 제공된 HTML만 사용했다. 셀 경로로 한컴 문서 모델을 삽입하고, 선택을 지운 뒤의 캐럿을 사용한다. 표 하나만 붙이는 경우에는 기존 칸별 HTML 처리를 유지한다.

원 PR을 단독 적용해도 충돌이 없다. 원 PR 사이에 필수 선행 관계는 없고 같은 브리지와 편집 명령 목록을 공유한다. 번호순 누적 결과는 병합 시뮬레이션의 트리와 일치했다.

## 검증 입력과 결과

`rhwp-studio/e2e/hwpjson-paste-in-cell-styles-issue7944.test.mjs`

issue_7944_paste_model_in_cell에서 본문·중첩 칸의 서식과 문단 나눔, 글과 표 혼합, HWP·HWPX 재열기, 거절 시 무변경을 확인했다. Chrome에서 손상된 입력의 HTML 복귀와 되돌리기까지 확인했다.

[편집기 검증](../assets/integration_10966_11004_20261228/browser/README.md) · [반복 저장](../assets/integration_10966_11004_20261228/roundtrip/README.md) · [보정 이유](../assets/integration_10966_11004_20261228/studio.md) · [로컬 검사](../assets/integration_10966_11004_20261228/local.md)

## 시각 증적과 남은 차이

편집 명령을 실행해야 차이가 나타나는 변경이다. 새로 만든 표의 상태와 실제 브라우저 입력을 판정 근거로 삼았다. 이 PR 자체에는 대조할 인쇄 TSV가 없다. [#11004의 조판 검증](../assets/integration_10966_11004_20261228/blank-pages/README.md)과 [#10994의 독립 인쇄 대조](../assets/integration_10966_11004_20261228/kli/README.md), [보호 문서 전쪽](../assets/integration_10966_11004_20261228/protected.tsv)에서 따로 검사했다.

한컴의 셀 붙이기 선택지와 엑셀을 포함한 여러 칸 덮어쓰기·끼워넣기 전체는 이번 변경으로 완료되지 않으므로 #7944는 열어 둔다.

## Merge 후 contributor PR comment 계획

병합 커밋과 통합 CI, 이 기록 및 브라우저 결과를 연결하고 보정이 필요했던 재현 조건과 수정 전후를 안내한다. 관련 이슈의 남은 범위를 구분한다.
