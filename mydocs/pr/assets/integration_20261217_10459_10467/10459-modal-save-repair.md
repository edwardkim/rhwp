# #10459 저장 단축키의 모달 경계 검토

원 PR은 편집기와 툴바에서 Ctrl/Meta+S의 문서 저장 경로를 복원했다. `Dialog.show()`는 document capture에서 입력란의 키 전파를 차단하면서 일반 입력의 기본 동작을 허용한다. 원 PR의 저장 기본 동작 차단은 document bubble에서 동작하기 때문에 모달 입력란에서는 도달하지 않는다.

통합 후보 `6fc5c95e43`의 실제 Studio와 fresh WASM을 Chromium에서 기동하고 쪽 설정 모달의 input을 대상으로 검사했다. `Ctrl+S`, `Meta+ㄴ`(KeyS), 조합 중 `Ctrl+Process`(KeyS)의 `defaultPrevented`가 세 번 모두 false였다. 모달 내부에서는 문서 저장을 시작하지 않고 브라우저의 페이지 저장 기본 동작도 차단해야 한다.

저장 단축키와 모달이 함께 활성일 때 document capture에서 기본 동작을 차단한다. 모달의 자체 키 처리·전파 제어 및 기존 편집기·툴바 저장 경로를 보존한다. 실제 모달 input의 CDP 키 입력과 한글 조합·Meta 입력 회귀를 기존 E2E에 추가한다.
