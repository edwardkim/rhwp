# PR #10829 검토 — fix(table): 줄·칸을 넣으면 커서가 있는 셀을 본뜬다 (#10799)

## 최종 판정

**승인** 원 head `9c84400f3719bb7a8723aaa8acfd24c60690c9c0`와 통합 검증 코드 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`를 구분했다. 병합 전 조건은 통합 CI 통과와 원 PR head 일치다.

## 접수와 적용

| 원 PR | 작성자 | 원 기준 | 변경 규모 | 접수 시 병합 상태 |
| --- | --- | --- | --- | --- |
| [#10829](https://github.com/edwardkim/rhwp/pull/10829) | anthem82 | `dd02c9d02b92115294c81d1a57dc735cced24d2e` | 4파일 +333 −17 | MERGEABLE |

통합 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 검토자 jangster77 배정을 확인한 뒤 적용했다. 작성자와 원 커밋을 대조했다.

- `9c84400f3719` → `723f57092bd1`

## 수정 내용과 검증

[원 PR](https://github.com/edwardkim/rhwp/pull/10829)의 기준 셀 선택 오류를 확인했다. 아래나 오른쪽에 새 칸을 넣어도 커서가 있던 줄의 테두리를 따른다. 열을 옮기기 전에 세로 병합 범위를 저장하고, 병합 시작 행에서만 원래 높이와 범위를 가진 셀을 만든다. 표 끝과 중첩 표도 포함했다.

[관계 회귀](../../../tests/cases/inserted_cells_copy_picked_line.rs)는 적용 전 1/6, 적용 후 6/6이었다. 분할 테두리 5건과 PDF에서 복원한 표의 경계 34건도 통과했다. [WASM 삽입 대조](../assets/oldest-batch36-20261225/10829/checks.json)는 3×3 표의 행·열, 삽입 방향, 위치, 병합 여부를 바꾼 24건에서 15/24 → 24/24로 개선됐다. 각 결과를 HWP와 HWPX로 저장해 다시 열고 편집 직후의 셀 속성 및 쪽수와 비교했다. 원 작성자의 한글 2022 실측과 이 검토의 합성 표 검증을 구분했다. 이 검증에서 한컴을 재실행하지 않았다.

[적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch36-20261225/local-validation.json) · [빌드 해시](../assets/oldest-batch36-20261225/builds.json) · [검증 입력](../assets/oldest-batch36-20261225/inputs.json)

## 검증 입력과 판정 범위

합성 표에서 행·열 삽입 직후와 저장 후의 셀 관계를 확인했다.  통합 후보의 별도 도형 줄 보정은 [#10790 분석](../../working/task_m100_10790_stage2.md)에서 다룬다.

**검증 입력 커밋 확인 — 충족**. 검증에 사용한 문서의 경로·출처·SHA-256을 [입력 대조표](../assets/oldest-batch36-20261225/inputs.json)에 기록했다. 실제 파일과 `git show 1f5eab5dee0e177b134220b25730a0a861625bc0:<path>`의 바이트를 대조했다. 동일 바이트의 저장본은 한 경로를 공유한다. Mac에서 빌드한 Native·fresh WASM과 최소 글꼴 격리 회귀를 구분했다. [검증 명령과 결과](../assets/oldest-batch36-20261225/local-validation.json)에 집중 236건 및 전체 16127건 통과와 제외 43건을 기록했다.



## Merge 후 contributor PR comment 계획

원 head와 병합 SHA, 검증한 범위와 한계를 `gh pr review 10829 --comment --body-file`로 전달하고 요청 정리와 종료를 확인한다.

커서 셀 기준으로 위·아래·왼쪽·오른쪽 삽입과 병합 셀을 확인한 회귀 6건, 저장 후 대조를 전달한다. 병합 커밋과 CI를 연결하고 게시 뒤 API로 본문·원 head 및 리뷰 요청 해소를 확인한다.
