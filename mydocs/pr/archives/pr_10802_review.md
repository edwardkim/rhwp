# PR #10802 검토 — fix(paste): 한컴오피스에서 붙인 문서를 저장하면 한컴이 열지 못하는 문제 (#10801)

## 최종 판정

**승인** 원 head `6c8281b6ee3ef8c8d3b894c37bac667f04f47081`와 통합 검증 코드 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`를 구분했다. 병합 전 조건은 통합 CI 통과와 원 PR head 일치다.

## 접수와 적용

| 원 PR | 작성자 | 원 기준 | 변경 규모 | 접수 시 병합 상태 |
| --- | --- | --- | --- | --- |
| [#10802](https://github.com/edwardkim/rhwp/pull/10802) | turbobit | `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0` | 5파일 +93 −15 | MERGEABLE |

통합 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 검토자 jangster77 배정을 확인한 뒤 적용했다. 작성자와 원 커밋을 대조했다.

- `f486fa2ccc1b` → `d24c55ab543f`
- `6c8281b6ee3e` → `973066c4b166`

## 수정 내용과 검증

[이슈 #10801](https://github.com/edwardkim/rhwp/issues/10801)의 `s14-controls.json`을 빈 문서와 기존 메모 모양이 두 개인 문서에 붙여넣었다. #9172의 누름틀·메모·꼬리말 보존 경로와 #10805의 클립보드 편집을 확인했다. 기본 메모 모양의 선언만 옮긴 상태에서 HWP의 실제 레코드가 부족했다. 현재 문서에 모양이 없으면 레코드와 XML을 함께 옮기고 기존 모양은 유지한다. DocInfo를 다시 기록할 때는 실제로 쓰는 레코드 수를 헤더에 넣는다.

[저장 검사](../../../tests/cases/memo_shape_and_replies.rs)와 [원본 및 출력 해시](../assets/oldest-batch36-20261225/10802/memo-preservation.json)를 확인했다. 새 WASM의 `pasteHwpJson` → `exportHwp` → 재열기에서 빈 문서와 반복 붙여넣기는 3/0 → 3/3, 기존 HWP·HWPX는 각각 3/2 → 2/2였다. 손상된 빈 문서를 열어 글자 모양을 변경한 저장본은 3/0 → 0/0이다. 어떤 경우에도 없는 레코드를 합성하지 않는다. 데이터를 고치지 않고 원본 DocInfo를 그대로 쓰는 경로는 범위 밖이다.

한컴 2020에서 [저장본](../../../tests/fixtures/issue_10801/candidate-blank.hwp)을 열어 [인쇄](../../../pdf/issue10801/candidate-blank-2020.pdf)했다. 6쪽에서 16개 구간의 시작과 끝 표식 32개가 모두 나왔다. 비어 있는 누름틀의 안내문은 인쇄에서 빠지며 메타데이터에는 유지된다. 실제 2022·2024 결과는 제보자의 기록이다. 이 검사는 저장 구조와 한컴에서 열리는지를 확인했다. 조판·시각 비교는 이 변경의 판정에 비해당이다.

IR의 두 입력은 동일 SHA-256 `ac3680f280f8c407ff7639d40fa6c10b14ae30580bee270a6cae3ea8910e1e40`이다. 원본에 선언 0·기록 1이 있어 재직렬화 후 1·1로 바뀐 두 행만 남겼다. 단위 검사의 개수 기대값은 유지하고 실제 레코드를 준비했다.

[적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch36-20261225/local-validation.json) · [빌드 해시](../assets/oldest-batch36-20261225/builds.json) · [검증 입력](../assets/oldest-batch36-20261225/inputs.json)

## 검증 입력과 판정 범위

메모 모양의 개수와 저장 레코드를 다룬다. 빈 문서, 기존 메모, 반복 붙여넣기와 기록 누락 문서를 구분했다. 문단의 줄·크기·분할·글꼴 선택 및 새 출력 좌표는 이 원 PR의 변경 범위에 해당하지 않는다. 통합 후보의 별도 도형 줄 보정은 [#10790 분석](../../working/task_m100_10790_stage2.md)에서 다룬다.

**검증 입력 커밋 확인 — 충족**. 검증에 사용한 문서의 경로·출처·SHA-256을 [입력 대조표](../assets/oldest-batch36-20261225/inputs.json)에 기록했다. 실제 파일과 `git show 1f5eab5dee0e177b134220b25730a0a861625bc0:<path>`의 바이트를 대조했다. 동일 바이트의 저장본은 한 경로를 공유한다. Mac에서 빌드한 Native·fresh WASM과 최소 글꼴 격리 회귀를 구분했다. [검증 명령과 결과](../assets/oldest-batch36-20261225/local-validation.json)에 집중 236건 및 전체 16127건 통과와 제외 43건을 기록했다.

## Merge 후 contributor PR comment 계획

원 head와 병합 SHA, 검증한 범위와 한계를 `gh pr review 10802 --comment --body-file`로 전달하고 요청 정리와 종료를 확인한다.

빈 문서와 반복 붙여넣기 3/3, 기존 문서 2/2의 메모 모양 선언·레코드를 확인했다. 한컴 2020의 6쪽 출력은 다시 열 수 있는지 확인하는 자료다. 병합 커밋과 CI를 연결하고 게시 뒤 API로 본문·원 head 및 리뷰 요청 해소를 확인한다.
