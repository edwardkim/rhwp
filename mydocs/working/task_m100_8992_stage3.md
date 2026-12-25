# #8992 누름틀이 있는 줄 삭제

Issue: #8992

[제보의 한글 2020 실측](https://github.com/edwardkim/rhwp/issues/8992)은 누름틀이 있는 줄의 DeleteLine이 false를 돌려주며 문서를 유지한다고 기록했다. [#10787](https://github.com/edwardkim/rhwp/pull/10787)의 `216f5d2f8f`는 표 행 삭제 및 블록 확장에 한정했다. 기존 원장 p6-deleteline은 일반 문단에서 DeleteLine과 DeleteLineEnd를 비교한다.

통합 후보 `1282f26a45`에서 `samples/누름틀-2024.hwp`의 첫 누름틀과 `samples/field-01.hwp`의 빈 누름틀에 각각 캐럿을 놓았다. 두 경우 모두 DeleteLine이 true를 반환하고 캐럿과 HWPX 저장 바이트를 변경했다. 원인은 `#runDeleteAction`이 줄 범위를 계산하고 누름틀 코드와 겹치는지 검사하기 전에 삭제를 실행하는 것이다.

선택이 없는 한 줄 삭제에서 실제 누름틀의 시작·끝 코드와 내용이 삭제 구간과 겹치면 변경을 거부한다. 셀 이름, 일반 줄, 명시적 블록 삭제는 기존 경로를 유지한다. 한글 2022 COM 등록은 win10-ted에서 2020으로 확인됐다. 호환 원장의 기준값을 갱신하지 않고 사용자 제보와 저장 바이트 보존만 검증한다.
