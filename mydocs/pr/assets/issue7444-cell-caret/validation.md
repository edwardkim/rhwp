# #7444 실제 캐럿 편집 검증

제보 ZIP의 3×3 셀 문서는 기존 `tests/fixtures/issue_9146/edge_t3x3.hwpx`와 SHA-256이 일치한다. 이 fixture의 셀에 글자처럼 취급하는 그림을 추가해 `3[그림]0`을 재현했다. 새 Native 코어의 논리 범위 API와 fresh WASM을 사용하는 Studio의 실제 `WasmBridge`, `CursorState`, `CommandHistory`를 대상으로 실행했다.

- 셀 전체 선택 길이 3, 전체 삭제 뒤 0. Undo/Redo로 기존 그림·문자 복원/삭제.
- 그림 뒤 캐럿 2에서 X 입력 시 `3[그림]X0`. Undo 후 `3[그림]0`.
- 위치 2의 forward Delete로 문자 0만 제거. 그림의 자리와 길이 보존.
- 위치 1의 forward Delete로 인라인 그림 제거. Undo/Redo로 그림 복원 및 재삭제.
- 그림 뒤 문자 복사 및 같은 위치 붙여넣기. 기존 flat 주소·cellPath 주소 각각 검증.
- 각 편집 단계 HWPX 재저장 및 재개방 후 논리 길이 일치.

실제 WASM 검사 1/1, 연관 Studio 경계 검사 84/84, 전체 Studio 검사 2,985 PASS, 0 FAIL, 2 skip. TypeScript `tsc --noEmit` 종료 코드 0. 기존 Studio 테스트의 mock 호출에는 편집 주소가 논리 캐럿이라는 인자를 추가해 실제 브리지 계약을 확인한다.

추가 실제 본문 시험: 공개 `tac.hwpx`와 동일한 저장소 fixture `edge_tac.hwpx`에서 `앞글[표]뒤글`을 만든 뒤 선택 삭제 및 복사, 글자 모양 적용, 입력, 단일 개체 삭제와 Undo/Redo를 확인했다. 실제 수정 전 `앞글뒤X글`로 입력되며 `3..5` 글자 모양 적용은 범위 오류를 반환했다. 새 Studio에서는 `앞글X뒤글`로 입력되고 뒤 두 글자만 굵게 적용된다. 원래 그림·표의 개체 사각형과 뒤 글자의 실제 TextRun 좌표를 대조하는 Native 관계형 회귀도 추가했다. 선택 범위 2..3은 본문 표, 셀의 범위 1..2는 인라인 그림의 실제 경계와 일치한다. HTML은 같은 클립보드 조각에서 만든다.

최소 글꼴 집중 회귀 12/12 PASS, 이 중 #7444 6건, #7483 1건, 패스스루 무효화 위임 가드 5건. 이전 전체 검사에서 새 공통 셀 삭제 함수로 위임하는 공개 API 2개가 미분류로 검출됐고, 실제 구역 원본 스트림 무효화 위치를 확인한 뒤 `DelegatesTo` 항목을 등록했다. 최신 집중 검사에서는 가드 전체가 통과했다.

최신 fresh WASM으로 Studio 전체 테스트 2,985 PASS / 0 FAIL / 2 skip, TypeScript 통과. 실제 Chrome headless에서 원 제보와 SHA가 같은 본문·셀 fixture를 파일 열기로 읽은 뒤 키 입력·선택 개체 Delete·Ctrl+Z를 실행했다. 본문 표 뒤 입력 `앞글X뒤글`/Undo 복원, 표 선택 Delete로 논리 길이 5→4 및 Undo 5 복원, 셀 그림 뒤 입력 `3X0`/Undo 복원, 그림만 선택 Delete로 논리 길이 3→2 및 Undo 3 복원을 확인했다. [본문 실제 선택 화면](browser-body-selection.png)과 [셀 실제 선택 화면](browser-cell-selection.png)이 실제 Chrome 화면이다. 첫 Vite cold start에서 앱 초기화 60초 대기가 끝났으나 콘솔 기록을 활성화한 독립 재실행은 모든 동작이 통과했다.

최종 최소 글꼴 전체 integration nextest는 15,460 PASS, 0 FAIL, 46 skip이며 종료 코드 0이다. 385.876초 실행한 실제 전체 결과를 기준으로 한다.
