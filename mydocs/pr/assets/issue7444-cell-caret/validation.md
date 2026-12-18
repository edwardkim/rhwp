# #7444 실제 캐럿 편집 검증

제보 ZIP의 3×3 셀 문서는 기존 `tests/fixtures/issue_9146/edge_t3x3.hwpx`와 SHA-256이 일치한다. 이 fixture의 셀에 글자처럼 취급하는 그림을 추가해 `3[그림]0`을 재현했다. 새 Native 코어의 논리 범위 API와 fresh WASM을 사용하는 Studio의 실제 `WasmBridge`, `CursorState`, `CommandHistory`를 대상으로 실행했다.

- 셀 전체 선택 길이 3, 전체 삭제 뒤 0. Undo/Redo로 기존 그림·문자 복원/삭제.
- 그림 뒤 캐럿 2에서 X 입력 시 `3[그림]X0`. Undo 후 `3[그림]0`.
- 위치 2의 forward Delete로 문자 0만 제거. 그림의 자리와 길이 보존.
- 위치 1의 forward Delete로 인라인 그림 제거. Undo/Redo로 그림 복원 및 재삭제.
- 그림 뒤 문자 복사 및 같은 위치 붙여넣기. 기존 flat 주소·cellPath 주소 각각 검증.
- 각 편집 단계 HWPX 재저장 및 재개방 후 논리 길이 일치.

실제 WASM 검사 1/1, 연관 Studio 경계 검사 84/84, 전체 Studio 검사 2,985 PASS, 0 FAIL, 2 skip. TypeScript `tsc --noEmit` 종료 코드 0. 기존 Studio 테스트의 mock 호출에는 편집 주소가 논리 캐럿이라는 인자를 추가해 실제 브리지 계약을 확인한다.
