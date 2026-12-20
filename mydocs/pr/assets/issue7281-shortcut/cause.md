# 원인

`table:delete-row-col`은 `Alt+Delete`로 등록되어 있으며, `input-handler-keyboard.ts`에서 `Alt+Backspace`는 별도 단어 삭제 경로로 처리한다. Mac의 물리 Delete 키는 브라우저에 Backspace로 전달된다. 기존 `formatShortcutLabel`이 Alt를 ⌥로 바꾸고 Delete를 그대로 표시해, 안내된 키와 실제 발동 조건이 달랐다. 제보자가 선택한 안내 수정에 맞춰 공통 표시 함수의 Mac 분기에서 forward-delete 조합만 `⌥+fn+Delete`로 나타낸다. 기존 Windows/Linux 경로와 키 입력 매핑을 보존한다.
