# #8018 날짜/시간 코드 삽입과 재열기

Windows의 한컴 2020 11.0.0.9172를 이용해 `InsertFieldDateTime` 및 `InsertDateCode`를 실제로 실행했다. 두 명령의 반환값은 true였으며 `GetTextFile("HWP", "")`로 얻은 HWP(14,336바이트)의 CTRL_HEADER는 각각 `%dte`(속성 0, extra 8, Command `:1년 2월 3일`)와 `%smr`(속성 1, extra 8, Command `$createtime`)이다. 만든 날짜는 이 실물의 `SUMMERY` 필드로 기록된다.

첫 날짜만 1999년으로 바꾼 HWPX의 한컴 2024 Hancom PDF 인쇄에서는 현재 날짜로 자동 갱신된다. `:1-2-3`, `:1. 2. 3.`, `:1/2/3`, `:2/3/1`, `:1년 2월 3일` 명령도 실제 인쇄에서 해석되며, 4·5·6은 시·분·요일 토큰임을 확인했다. 기존 필드 경계/텍스트 교체 로직을 재사용하고, 본문·중첩 경로·머리말/꼬리말 삽입 API에 반영한다. 알려진 날짜 코드만 재열기에서 갱신한다. 만든 날짜는 문서 요약의 생성 시각을 소비하며, 명시적 생성 시각이 없는 새 문서에는 삽입 시각을 기록한다.

집중 회귀 테스트에서 오래된 날짜로 저장한 HWPX의 현재 날짜 갱신·HWP/HWPX 재열기 및 본문/표/머리말 삽입 2건을 모두 통과했다.

실물 한컴 2020 저장본의 독립 Print 전 1쪽을 대조했다. Native 및 fresh WASM 각각 100.00%이며 날짜 두 필드가 정상적으로 보인다. [Native](native/review_001.png), [WASM](wasm/review_001.png), [검증 해시](visual-validation.json).
