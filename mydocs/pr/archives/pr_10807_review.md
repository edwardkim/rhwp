# PR #10807 검토 — fix(object): 그림도 도형과 한 줄로 앞뒤 순서를 바꾼다 (#10796)

## 최종 판정

**승인** 원 head `b1a644145984f5c5785ec3e218c2a717db530af6`와 통합 검증 코드 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`를 구분했다. 병합 전 조건은 통합 CI 통과와 원 PR head 일치다.

## 접수와 적용

| 원 PR | 작성자 | 원 기준 | 변경 규모 | 접수 시 병합 상태 |
| --- | --- | --- | --- | --- |
| [#10807](https://github.com/edwardkim/rhwp/pull/10807) | anthem82 | `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0` | 4파일 +364 −19 | MERGEABLE |

통합 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 검토자 jangster77 배정을 확인한 뒤 적용했다. 작성자와 원 커밋을 대조했다.

- `b1a644145984` → `6c7d49f4cf7e`

## 수정 내용과 검증

[이슈 #10796](https://github.com/edwardkim/rhwp/issues/10796)은 본문 그림과 도형의 순서 명령이 대상 그림을 건너뛰는 문제다. [패치 0053 사용 허락](https://github.com/pblsketch/ieumoffice/issues/1065)과 원 커밋의 공동 저자를 확인했다. 본문에서 그림과 도형이 같은 순서 목록을 사용한다. 수식과 함께 나열하는 경로에서도 대상과 이웃의 변경 값을 둘 다 복원한다.

[편집 회귀](../../../tests/cases/picture_stack_order.rs)에서 네 방향 이동, 한 단계 교환, 이미 맨 앞에서의 무변경, 되돌린 저장 바이트, HWP와 HWPX 재열기 순위를 확인했다. [Studio 명령 검사](../../../rhwp-studio/tests/picture-stack-order-command.test.ts)는 셀과 각주·미주·머리말·꼬리말의 그림, 표에서 명령 전달을 막는다. 브라우저에서 undo 계약도 확인했다.

문서 열기의 조판과 그리기 구현은 비해당이다. 편집 명령이 바꾼 순위와 재열기만 판정했다. 문단·단 기준 그림끼리의 화면 표시 문제는 [#10797](https://github.com/edwardkim/rhwp/issues/10797)에 남는다. 한컴 2022 재열기는 원 이슈에서 제시한 조건이다.

[적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch36-20261225/local-validation.json) · [빌드 해시](../assets/oldest-batch36-20261225/builds.json) · [검증 입력](../assets/oldest-batch36-20261225/inputs.json)

## 검증 입력과 판정 범위

본문 그림·도형의 순서를 바꾸는 명령과 저장 순서를 검토했다. 셀과 하위 영역 차단, 원래 순서 복원과 재열기를 검증했다. 문단의 줄·크기·분할·글꼴 선택 및 새 출력 좌표는 이 원 PR의 변경 범위에 해당하지 않는다. 통합 후보의 별도 도형 줄 보정은 [#10790 분석](../../working/task_m100_10790_stage2.md)에서 다룬다.

**검증 입력 커밋 확인 — 충족**. 검증에 사용한 문서의 경로·출처·SHA-256을 [입력 대조표](../assets/oldest-batch36-20261225/inputs.json)에 기록했다. 실제 파일과 `git show 1f5eab5dee0e177b134220b25730a0a861625bc0:<path>`의 바이트를 대조했다. 동일 바이트의 저장본은 한 경로를 공유한다. Mac에서 빌드한 Native·fresh WASM과 최소 글꼴 격리 회귀를 구분했다. [검증 명령과 결과](../assets/oldest-batch36-20261225/local-validation.json)에 집중 236건 및 전체 16127건 통과와 제외 43건을 기록했다.

## Merge 후 contributor PR comment 계획

원 head와 병합 SHA, 검증한 범위와 한계를 `gh pr review 10807 --comment --body-file`로 전달하고 요청 정리와 종료를 확인한다.

네 방향 이동·되돌리기와 HWP·HWPX 재열기를 확인했다. 문단·단 기준 그림의 표시 문제는 #10797로 구분한다. 병합 커밋과 CI를 연결하고 게시 뒤 API로 본문·원 head 및 리뷰 요청 해소를 확인한다.
